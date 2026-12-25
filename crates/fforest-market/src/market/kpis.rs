//! `FMT-KPI-1` (`registries/kpis.toml`) schema, validating §30.6 TOML reader, and dated
//! rule-edition evaluation (§26.8, `BD-583`, `B3D-WP-06b-11`, Gemini §24).
//!
//! Pure K2 module (`BitwisePortable`, zero `HashMap` iteration). Rows are parsed strictly via
//! `fforest_core::registry::parse` (refusing constructs outside the §30.6 subset with
//! `FFOREST-REF-527`, exit 8), validated for structural invariants on load (`FFOREST-REF-218`,
//! exit 8), and P-8 JSON hashed with `derive_key("FMT-KPI-1")`. Period fit and missing
//! `rules_version` / `basis` checks run at evaluation time (`FFOREST-REF-512`, exit 3).

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{
    ClaimId, ClaimRef, Digest32, MethodEditionId, MetricRef, SourceId, valid_key,
};
use fforest_core::money::{Financing, MoneyBasis, PriceLevel, TaxBasis};
use fforest_core::refusal::RefusalCode;
use fforest_core::registry::{self, Table as TomlTable, Value as TomlValue};
use fforest_core::time::{CivilDate, ForestTime, PeriodId, PeriodKind, days_in_month};
use fforest_core::units::{BasisSet, BasisTag, MeasurandId, QuantityKind, RuleEditionId};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

/// Domain-separation context for `FMT-KPI-1` row digests (§26.8).
pub const FMT_KPI_DOMAIN: &str = "FMT-KPI-1";

/// Domain-separation context for the sorted `FMT-KPI-1` manifest digest.
pub const FMT_KPI_MANIFEST_DOMAIN: &str = "FMT-KPI-1/manifest";

/// Refusal code for invalid/malformed KPI registry rows (`FFOREST-REF-218`, exit 8).
pub const REF_KPI_INVALID: RefusalCode = RefusalCode(218);

/// Refusal code for missing rules version, missing basis, or out-of-range effective window
/// at evaluation (`FFOREST-REF-512`, exit 3).
pub const REF_KPI_RULES_OR_BASIS: RefusalCode = RefusalCode(512);

/// Refusal code for TOML outside the §30.6 subset (`FFOREST-REF-527`, exit 8).
pub const REF_KPI_SUBSET: RefusalCode = RefusalCode(527);

/// Registered key of a [`KpiDef`] (§26.8).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct KpiId(pub String);

impl KpiId {
    pub fn new(id: impl Into<String>) -> Result<Self, KpiError> {
        let id = id.into();
        if !valid_key(&id) {
            return Err(KpiError::invalid("kpi.id", "must be a non-empty valid key"));
        }
        Ok(Self(id))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for KpiId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Kind of dated rule edition in `registries/kpis.toml` (§26.8).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum KpiRuleKind {
    Kpi,
    CashBridge,
    QoePack,
}

impl KpiRuleKind {
    pub const ALL: [Self; 3] = [Self::Kpi, Self::CashBridge, Self::QoePack];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Kpi => "Kpi",
            Self::CashBridge => "CashBridge",
            Self::QoePack => "QoePack",
        }
    }
}

impl FromStr for KpiRuleKind {
    type Err = KpiError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Kpi" => Ok(Self::Kpi),
            "CashBridge" => Ok(Self::CashBridge),
            "QoePack" => Ok(Self::QoePack),
            other => Err(KpiError::invalid(
                "rule_edition.kind",
                format!("unknown KpiRuleKind '{other}' (expected Kpi, CashBridge, or QoePack)"),
            )),
        }
    }
}

/// Dated rule edition row (`[[rule_edition]]`, §26.8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KpiRuleEdition {
    pub id: RuleEditionId,
    pub kind: KpiRuleKind,
    pub effective_start: CivilDate,
    pub effective_end: CivilDate,
    pub fixture: bool,
    pub evidence: Option<String>,
}

/// KPI formula specification (`[kpi.formula]`, `B3D-WP-06b-11`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum KpiFormula {
    Ratio { num: MetricRef, den: MetricRef },
    Sum(Vec<MetricRef>),
    Claim(ClaimRef),
}

impl KpiFormula {
    pub const fn kind_name(&self) -> &'static str {
        match self {
            Self::Ratio { .. } => "Ratio",
            Self::Sum(_) => "Sum",
            Self::Claim(_) => "Claim",
        }
    }
}

/// Registered KPI definition (`[[kpi]]`, §26.8, `B3D-WP-06b-11`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KpiDef {
    pub id: KpiId,
    pub formula: KpiFormula,
    pub per: MeasurandId,
    pub basis: Option<MoneyBasis>,
    pub rules_version: Option<RuleEditionId>,
    pub excludes: Vec<u8>,
    pub higher_is_better: bool,
    pub fixture: bool,
    pub evidence: Option<String>,
    pub cohort: Option<String>,
}

/// KPI effect attached to a §20.8 `CapitalCandidate` (§26.8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KpiEffect {
    pub kpi: KpiId,
    pub delta: ClaimRef,
    pub at: ForestTime,
}

/// Structured refusal from loading or evaluating `FMT-KPI-1`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KpiError {
    pub code: RefusalCode,
    pub exit: u8,
    pub field: String,
    pub detail: String,
}

impl KpiError {
    pub fn invalid(field: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            code: REF_KPI_INVALID,
            exit: 8,
            field: field.into(),
            detail: detail.into(),
        }
    }

    pub fn rules_or_basis(field: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            code: REF_KPI_RULES_OR_BASIS,
            exit: 3,
            field: field.into(),
            detail: detail.into(),
        }
    }

    pub fn subset(detail: impl Into<String>) -> Self {
        Self {
            code: REF_KPI_SUBSET,
            exit: 8,
            field: "registry.toml".to_owned(),
            detail: detail.into(),
        }
    }
}

impl fmt::Display for KpiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-{} (exit {}) [{}]: {}",
            self.code.0, self.exit, self.field, self.detail
        )
    }
}

impl std::error::Error for KpiError {}

/// Compute the inclusive civil end date of a [`PeriodId`] (§26.8).
///
/// - `Month(m)`: last civil day of month `m` of `year` (leap-aware)
/// - `Quarter(q)`: last civil day of month `3 * q` of `year`
/// - `Year`: December 31 of `year`
pub fn civil_end(period: PeriodId) -> Result<CivilDate, KpiError> {
    period
        .validate()
        .map_err(|_| KpiError::invalid("period", format!("invalid PeriodId {period:?}")))?;
    let year = i32::from(period.year);
    let month = match period.kind {
        PeriodKind::Month(m) => m,
        PeriodKind::Quarter(q) => q * 3,
        PeriodKind::Year => 12,
    };
    let last_day = days_in_month(year, month)
        .ok_or_else(|| KpiError::invalid("period", format!("invalid month {month}")))?;
    CivilDate::new(year, month, last_day)
        .map_err(|e| KpiError::invalid("period", format!("invalid period end date: {e}")))
}

/// Parse an exact quoted `"YYYY-MM-DD"` civil date string.
pub fn parse_civil_date(s: &str, field: &str) -> Result<CivilDate, KpiError> {
    let bytes = s.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes[0..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || !bytes[8..10].iter().all(u8::is_ascii_digit)
    {
        return Err(KpiError::invalid(
            field,
            format!("expected quoted YYYY-MM-DD date, got '{s}'"),
        ));
    }
    let year: i32 = s[0..4]
        .parse()
        .map_err(|_| KpiError::invalid(field, format!("invalid year in '{s}'")))?;
    let month: u8 = s[5..7]
        .parse()
        .map_err(|_| KpiError::invalid(field, format!("invalid month in '{s}'")))?;
    let day: u8 = s[8..10]
        .parse()
        .map_err(|_| KpiError::invalid(field, format!("invalid day in '{s}'")))?;
    CivilDate::new(year, month, day)
        .map_err(|e| KpiError::invalid(field, format!("invalid civil date '{s}': {e}")))
}

/// Format a [`ClaimRef`] into its canonical text spelling (`CLM-<64hex>[@<64hex>]`).
pub fn format_claim_ref(claim: ClaimRef) -> String {
    match claim.assessment {
        Some(a) => format!("CLM-{}@{}", claim.id.0.to_hex(), a.to_hex()),
        None => format!("CLM-{}", claim.id.0.to_hex()),
    }
}

/// Parse a `ClaimRef` text spelling (`CLM-<64hex>` or `<64hex>`, optional `@<64hex>`).
pub fn parse_claim_ref(s: &str, field: &str) -> Result<ClaimRef, KpiError> {
    let body = s.strip_prefix("CLM-").unwrap_or(s);
    let (id_hex, assess_hex) = match body.split_once('@') {
        Some((a, b)) => (a, Some(b)),
        None => (body, None),
    };
    let id = Digest32::from_hex_full(id_hex)
        .map_err(|_| KpiError::invalid(field, format!("invalid ClaimRef digest '{s}'")))?;
    let assessment = match assess_hex {
        Some(h) => Some(
            Digest32::from_hex_full(h)
                .map_err(|_| KpiError::invalid(field, format!("invalid ClaimRef assessment '{s}'")))?,
        ),
        None => None,
    };
    Ok(ClaimRef {
        id: ClaimId(id),
        assessment,
    })
}

/// Canonical P-8 JSON value for a [`KpiRuleEdition`].
pub fn rule_edition_to_value(row: &KpiRuleEdition) -> Value {
    obj([
        ("row_kind", Value::str("rule_edition")),
        ("id", Value::Str(row.id.0.clone())),
        ("kind", Value::str(row.kind.as_str())),
        ("effective_start", Value::Str(row.effective_start.to_string())),
        ("effective_end", Value::Str(row.effective_end.to_string())),
        ("fixture", Value::Bool(row.fixture)),
        (
            "evidence",
            row.evidence
                .as_ref()
                .map_or(Value::Null, |s| Value::Str(s.clone())),
        ),
    ])
}

/// Canonical P-8 JSON value for a [`KpiFormula`].
pub fn formula_to_value(formula: &KpiFormula) -> Value {
    match formula {
        KpiFormula::Ratio { num, den } => obj([
            ("kind", Value::str("Ratio")),
            ("num", Value::Str(num.0.clone())),
            ("den", Value::Str(den.0.clone())),
        ]),
        KpiFormula::Sum(terms) => obj([
            ("kind", Value::str("Sum")),
            (
                "terms",
                Value::Array(terms.iter().map(|m| Value::Str(m.0.clone())).collect()),
            ),
        ]),
        KpiFormula::Claim(claim) => obj([
            ("kind", Value::str("Claim")),
            ("claim", Value::Str(format_claim_ref(*claim))),
        ]),
    }
}

/// Canonical P-8 JSON value for a [`KpiDef`].
pub fn kpi_def_to_value(row: &KpiDef) -> Value {
    obj([
        ("row_kind", Value::str("kpi")),
        ("id", Value::Str(row.id.0.clone())),
        ("formula", formula_to_value(&row.formula)),
        ("per", row.per.to_value()),
        (
            "basis",
            row.basis
                .as_ref()
                .map_or(Value::Null, Canonical::to_value),
        ),
        (
            "rules_version",
            row.rules_version
                .as_ref()
                .map_or(Value::Null, |r| Value::Str(r.0.clone())),
        ),
        (
            "excludes",
            Value::Array(row.excludes.iter().map(|&c| Value::Int(i128::from(c))).collect()),
        ),
        ("higher_is_better", Value::Bool(row.higher_is_better)),
        ("fixture", Value::Bool(row.fixture)),
        (
            "evidence",
            row.evidence
                .as_ref()
                .map_or(Value::Null, |s| Value::Str(s.clone())),
        ),
        (
            "cohort",
            row.cohort
                .as_ref()
                .map_or(Value::Null, |s| Value::Str(s.clone())),
        ),
    ])
}

/// P-8 JSON digest of one `[[rule_edition]]` row under `derive_key("FMT-KPI-1")`.
pub fn rule_edition_digest(row: &KpiRuleEdition) -> Result<Digest32, KpiError> {
    let bytes = canonical::encode(&rule_edition_to_value(row))
        .map_err(|e| KpiError::invalid("rule_edition.canonical", e.to_string()))?;
    Ok(Digest32::derive(FMT_KPI_DOMAIN, &bytes))
}

/// P-8 JSON digest of one `[[kpi]]` row under `derive_key("FMT-KPI-1")`.
pub fn kpi_def_digest(row: &KpiDef) -> Result<Digest32, KpiError> {
    let bytes = canonical::encode(&kpi_def_to_value(row))
        .map_err(|e| KpiError::invalid("kpi.canonical", e.to_string()))?;
    Ok(Digest32::derive(FMT_KPI_DOMAIN, &bytes))
}

/// One decoded, hashed `[[kpi]]` entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HashedKpiRow {
    pub def: KpiDef,
    pub digest: Digest32,
}

/// One decoded, hashed `[[rule_edition]]` entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HashedRuleEditionRow {
    pub edition: KpiRuleEdition,
    pub digest: Digest32,
}

/// Validated `FMT-KPI-1` registry loaded from `registries/kpis.toml`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KpiRegistry {
    kpis: BTreeMap<KpiId, HashedKpiRow>,
    editions: BTreeMap<RuleEditionId, HashedRuleEditionRow>,
    manifest_digest: Digest32,
}

/// Outcome of evaluating a KPI definition as of a reporting period.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KpiEvaluationCheck<'a> {
    pub kpi: &'a KpiDef,
    pub period: PeriodId,
    pub period_end: CivilDate,
    pub basis: &'a MoneyBasis,
    pub edition: Option<&'a KpiRuleEdition>,
}

impl KpiRegistry {
    /// Parse and validate `FMT-KPI-1` bytes under the §30.6 TOML subset.
    pub fn from_toml_bytes(file: &str, bytes: &[u8]) -> Result<Self, KpiError> {
        let doc = registry::parse(file, bytes).map_err(|e| KpiError::subset(e.to_string()))?;
        for (key, _) in &doc.root.entries {
            if key != "kpi" && key != "rule_edition" {
                return Err(KpiError::invalid(
                    format!("{file}.{key}"),
                    format!("unexpected top-level key '{key}' (expected [[kpi]] or [[rule_edition]])"),
                ));
            }
        }

        let mut editions = BTreeMap::new();
        if let Some(raw_editions) = doc.root.get("rule_edition") {
            let TomlValue::Array(items) = raw_editions else {
                return Err(KpiError::invalid(
                    "rule_edition",
                    "expected [[rule_edition]] array of tables",
                ));
            };
            for (idx, item) in items.iter().enumerate() {
                let TomlValue::Table(tbl) = item else {
                    return Err(KpiError::invalid(
                        format!("rule_edition[{idx}]"),
                        "expected table",
                    ));
                };
                let ed = parse_rule_edition(tbl, idx)?;
                let digest = rule_edition_digest(&ed)?;
                if editions
                    .insert(
                        ed.id.clone(),
                        HashedRuleEditionRow {
                            edition: ed,
                            digest,
                        },
                    )
                    .is_some()
                {
                    return Err(KpiError::invalid(
                        format!("rule_edition[{idx}].id"),
                        "duplicate [[rule_edition]] id",
                    ));
                }
            }
        }

        let mut kpis = BTreeMap::new();
        if let Some(raw_kpis) = doc.root.get("kpi") {
            let TomlValue::Array(items) = raw_kpis else {
                return Err(KpiError::invalid("kpi", "expected [[kpi]] array of tables"));
            };
            for (idx, item) in items.iter().enumerate() {
                let TomlValue::Table(tbl) = item else {
                    return Err(KpiError::invalid(format!("kpi[{idx}]"), "expected table"));
                };
                let def = parse_kpi_def(tbl, idx)?;
                if let Some(rv) = &def.rules_version {
                    match editions.get(rv) {
                        Some(row) if row.edition.kind == KpiRuleKind::Kpi => {}
                        Some(row) => {
                            return Err(KpiError::invalid(
                                format!("kpi[{}].rules_version", def.id),
                                format!(
                                    "rules_version '{}' has kind {}, expected Kpi",
                                    rv.0,
                                    row.edition.kind.as_str()
                                ),
                            ));
                        }
                        None => {
                            return Err(KpiError::invalid(
                                format!("kpi[{}].rules_version", def.id),
                                format!("rules_version '{}' names no [[rule_edition]]", rv.0),
                            ));
                        }
                    }
                }
                let digest = kpi_def_digest(&def)?;
                if kpis
                    .insert(def.id.clone(), HashedKpiRow { def, digest })
                    .is_some()
                {
                    return Err(KpiError::invalid(
                        format!("kpi[{idx}].id"),
                        "duplicate [[kpi]] id",
                    ));
                }
            }
        }

        let manifest_val = obj([
            (
                "rule_editions",
                Value::Array(
                    editions
                        .iter()
                        .map(|(id, row)| {
                            obj([
                                ("id", Value::Str(id.0.clone())),
                                ("digest", row.digest.to_value()),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "kpis",
                Value::Array(
                    kpis.iter()
                        .map(|(id, row)| {
                            obj([
                                ("id", Value::Str(id.0.clone())),
                                ("digest", row.digest.to_value()),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]);
        let manifest_bytes = canonical::encode(&manifest_val)
            .map_err(|e| KpiError::invalid("manifest", e.to_string()))?;
        let manifest_digest = Digest32::derive(FMT_KPI_MANIFEST_DOMAIN, &manifest_bytes);

        Ok(Self {
            kpis,
            editions,
            manifest_digest,
        })
    }

    /// Sorted `[[kpi]]` rows.
    pub fn kpis(&self) -> impl Iterator<Item = &HashedKpiRow> {
        self.kpis.values()
    }

    /// Sorted `[[rule_edition]]` rows.
    pub fn rule_editions(&self) -> impl Iterator<Item = &HashedRuleEditionRow> {
        self.editions.values()
    }

    /// Look up one KPI row by id.
    pub fn get_kpi(&self, id: &KpiId) -> Option<&HashedKpiRow> {
        self.kpis.get(id)
    }

    /// Look up one rule edition by id.
    pub fn get_edition(&self, id: &RuleEditionId) -> Option<&HashedRuleEditionRow> {
        self.editions.get(id)
    }

    /// Overall `FMT-KPI-1` manifest digest.
    pub fn manifest_digest(&self) -> Digest32 {
        self.manifest_digest
    }

    /// Check whether `rules_version` fits `kind` and `period`'s inclusive civil end date (§26.8).
    ///
    /// Refuses `FFOREST-REF-512` (exit 3) when:
    /// - `rules_version` is `None` and `requires_rules` is true;
    /// - `rules_version` names no `[[rule_edition]]` of `kind`; or
    /// - `civil_end(period)` lies outside `[effective_start, effective_end]`.
    pub fn fits(
        &self,
        rules_version: Option<&RuleEditionId>,
        kind: KpiRuleKind,
        period: PeriodId,
        requires_rules: bool,
    ) -> Result<Option<&KpiRuleEdition>, KpiError> {
        let end = civil_end(period)?;
        let Some(ver) = rules_version else {
            if requires_rules {
                return Err(KpiError::rules_or_basis(
                    "rules_version",
                    format!(
                        "missing rules_version for {} evaluation in period {:?}; run `fforest acct bridge --period <p>` / supply version and basis",
                        kind.as_str(),
                        period
                    ),
                ));
            }
            return Ok(None);
        };
        let Some(row) = self.editions.get(ver) else {
            return Err(KpiError::rules_or_basis(
                "rules_version",
                format!("rules_version '{}' not found in registries/kpis.toml", ver.0),
            ));
        };
        if row.edition.kind != kind {
            return Err(KpiError::rules_or_basis(
                "rules_version",
                format!(
                    "rules_version '{}' has kind {}, expected {}",
                    ver.0,
                    row.edition.kind.as_str(),
                    kind.as_str()
                ),
            ));
        }
        if end < row.edition.effective_start || end > row.edition.effective_end {
            return Err(KpiError::rules_or_basis(
                "rules_version",
                format!(
                    "period end {} outside effective window [{}..={}] for edition '{}'",
                    end, row.edition.effective_start, row.edition.effective_end, ver.0
                ),
            ));
        }
        Ok(Some(&row.edition))
    }

    /// Evaluate a registered KPI for `period` with an explicit rule requirement flag.
    ///
    /// Refuses `FFOREST-REF-512` (exit 3) on missing basis, missing `rules_version` when
    /// `requires_rules` is true, or an edition window not covering `civil_end(period)`.
    pub fn evaluate_as_of(
        &self,
        id: &KpiId,
        kind: KpiRuleKind,
        period: PeriodId,
        requires_rules: bool,
    ) -> Result<KpiEvaluationCheck<'_>, KpiError> {
        let row = self
            .kpis
            .get(id)
            .ok_or_else(|| KpiError::invalid("kpi.id", format!("unknown KPI '{id}'")))?;
        let Some(basis) = row.def.basis.as_ref() else {
            return Err(KpiError::rules_or_basis(
                format!("kpi[{id}].basis"),
                "missing MoneyBasis at KPI evaluation; supply version and basis",
            ));
        };
        let edition = self.fits(row.def.rules_version.as_ref(), kind, period, requires_rules)?;
        let period_end = civil_end(period)?;
        Ok(KpiEvaluationCheck {
            kpi: &row.def,
            period,
            period_end,
            basis,
            edition,
        })
    }

    /// Serialize this registry back to canonical §30.6 TOML bytes for deterministic round-trip checks.
    pub fn to_toml_string(&self) -> String {
        let mut out = String::new();
        for row in self.editions.values() {
            let ed = &row.edition;
            out.push_str("[[rule_edition]]\n");
            out.push_str(&format!("id = {}\n", quote_str(&ed.id.0)));
            out.push_str(&format!("kind = {}\n", quote_str(ed.kind.as_str())));
            out.push_str(&format!(
                "effective_start = {}\n",
                quote_str(&ed.effective_start.to_string())
            ));
            out.push_str(&format!(
                "effective_end = {}\n",
                quote_str(&ed.effective_end.to_string())
            ));
            if ed.fixture {
                out.push_str("fixture = true\n");
            }
            if let Some(ev) = &ed.evidence {
                out.push_str(&format!("evidence = {}\n", quote_str(ev)));
            }
            out.push('\n');
        }
        for row in self.kpis.values() {
            let k = &row.def;
            out.push_str("[[kpi]]\n");
            out.push_str(&format!("id = {}\n", quote_str(&k.id.0)));
            if let Some(rv) = &k.rules_version {
                out.push_str(&format!("rules_version = {}\n", quote_str(&rv.0)));
            }
            let excl: Vec<String> = k.excludes.iter().map(u8::to_string).collect();
            out.push_str(&format!("excludes = [{}]\n", excl.join(", ")));
            out.push_str(&format!("higher_is_better = {}\n", k.higher_is_better));
            if k.fixture {
                out.push_str("fixture = true\n");
            }
            if let Some(ev) = &k.evidence {
                out.push_str(&format!("evidence = {}\n", quote_str(ev)));
            }
            if let Some(c) = &k.cohort {
                out.push_str(&format!("cohort = {}\n", quote_str(c)));
            }
            out.push_str("\n[kpi.formula]\n");
            match &k.formula {
                KpiFormula::Ratio { num, den } => {
                    out.push_str("kind = \"Ratio\"\n");
                    out.push_str(&format!("num = {}\n", quote_str(&num.0)));
                    out.push_str(&format!("den = {}\n", quote_str(&den.0)));
                }
                KpiFormula::Sum(terms) => {
                    out.push_str("kind = \"Sum\"\n");
                    let items: Vec<String> = terms.iter().map(|t| quote_str(&t.0)).collect();
                    out.push_str(&format!("terms = [{}]\n", items.join(", ")));
                }
                KpiFormula::Claim(c) => {
                    out.push_str("kind = \"Claim\"\n");
                    out.push_str(&format!("claim = {}\n", quote_str(&format_claim_ref(*c))));
                }
            }
            out.push_str("\n[kpi.per]\n");
            out.push_str(&format!("kind = {}\n", quote_str(k.per.kind.as_str())));
            out.push_str(&format!("method = {}\n", quote_str(&k.per.method.0)));
            let bases: Vec<String> = k
                .per
                .bases
                .iter()
                .map(|b| quote_str(&b.to_string()))
                .collect();
            out.push_str(&format!("bases = [{}]\n", bases.join(", ")));
            if let Some(basis) = &k.basis {
                out.push_str("\n[kpi.basis]\n");
                match &basis.level {
                    PriceLevel::Nominal => out.push_str("level = \"Nominal\"\n"),
                    PriceLevel::Real { base, deflator } => {
                        out.push_str("level = \"Real\"\n");
                        out.push_str(&format!(
                            "level_base_micros = {}\n",
                            base.to_canonical_micros()
                        ));
                        out.push_str(&format!("level_deflator = {}\n", quote_str(&deflator.0)));
                    }
                }
                match &basis.tax {
                    TaxBasis::PreTax => out.push_str("tax = \"PreTax\"\n"),
                    TaxBasis::AfterTax { entity, regime } => {
                        out.push_str("tax = \"AfterTax\"\n");
                        out.push_str(&format!("tax_entity = {}\n", quote_str(entity)));
                        out.push_str(&format!("tax_regime = {}\n", quote_str(&regime.0)));
                    }
                }
                let fin = match basis.financing {
                    Financing::Unlevered => "Unlevered",
                    Financing::Levered => "Levered",
                };
                out.push_str(&format!("financing = {}\n", quote_str(fin)));
            }
            out.push('\n');
        }
        out
    }
}

fn quote_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn require_str<'a>(tbl: &'a TomlTable, key: &str, ctx: &str) -> Result<&'a str, KpiError> {
    match tbl.get(key) {
        Some(TomlValue::Str(s)) => Ok(s.as_str()),
        Some(_) => Err(KpiError::invalid(
            format!("{ctx}.{key}"),
            "expected string value",
        )),
        None => Err(KpiError::invalid(
            format!("{ctx}.{key}"),
            "missing required string field",
        )),
    }
}

fn optional_str<'a>(tbl: &'a TomlTable, key: &str, ctx: &str) -> Result<Option<&'a str>, KpiError> {
    match tbl.get(key) {
        Some(TomlValue::Str(s)) => Ok(Some(s.as_str())),
        Some(_) => Err(KpiError::invalid(
            format!("{ctx}.{key}"),
            "expected string value",
        )),
        None => Ok(None),
    }
}

fn optional_bool(tbl: &TomlTable, key: &str, ctx: &str, default: bool) -> Result<bool, KpiError> {
    match tbl.get(key) {
        Some(TomlValue::Bool(b)) => Ok(*b),
        Some(_) => Err(KpiError::invalid(
            format!("{ctx}.{key}"),
            "expected boolean value",
        )),
        None => Ok(default),
    }
}

fn require_bool(tbl: &TomlTable, key: &str, ctx: &str) -> Result<bool, KpiError> {
    match tbl.get(key) {
        Some(TomlValue::Bool(b)) => Ok(*b),
        Some(_) => Err(KpiError::invalid(
            format!("{ctx}.{key}"),
            "expected boolean value",
        )),
        None => Err(KpiError::invalid(
            format!("{ctx}.{key}"),
            "missing required boolean field",
        )),
    }
}

fn require_table<'a>(tbl: &'a TomlTable, key: &str, ctx: &str) -> Result<&'a TomlTable, KpiError> {
    match tbl.get(key) {
        Some(TomlValue::Table(sub)) => Ok(sub),
        Some(_) => Err(KpiError::invalid(
            format!("{ctx}.{key}"),
            "expected subtable",
        )),
        None => Err(KpiError::invalid(
            format!("{ctx}.{key}"),
            "missing required subtable",
        )),
    }
}

fn reject_unknown_keys(tbl: &TomlTable, allowed: &[&str], ctx: &str) -> Result<(), KpiError> {
    for (k, _) in &tbl.entries {
        if !allowed.contains(&k.as_str()) {
            return Err(KpiError::invalid(
                format!("{ctx}.{k}"),
                format!("unknown key '{k}'"),
            ));
        }
    }
    Ok(())
}

fn parse_rule_edition(tbl: &TomlTable, idx: usize) -> Result<KpiRuleEdition, KpiError> {
    let ctx = format!("rule_edition[{idx}]");
    reject_unknown_keys(
        tbl,
        &[
            "id",
            "kind",
            "effective_start",
            "effective_end",
            "fixture",
            "evidence",
        ],
        &ctx,
    )?;
    let id_str = require_str(tbl, "id", &ctx)?;
    if !valid_key(id_str) {
        return Err(KpiError::invalid(
            format!("{ctx}.id"),
            "rule_edition id must be a non-empty valid key",
        ));
    }
    let kind = require_str(tbl, "kind", &ctx)?.parse::<KpiRuleKind>()?;
    let effective_start = parse_civil_date(
        require_str(tbl, "effective_start", &ctx)?,
        &format!("{ctx}.effective_start"),
    )?;
    let effective_end = parse_civil_date(
        require_str(tbl, "effective_end", &ctx)?,
        &format!("{ctx}.effective_end"),
    )?;
    if effective_start > effective_end {
        return Err(KpiError::invalid(
            format!("{ctx}.effective_start"),
            format!(
                "effective_start ({effective_start}) must be <= effective_end ({effective_end})"
            ),
        ));
    }
    let fixture = optional_bool(tbl, "fixture", &ctx, false)?;
    let evidence = optional_str(tbl, "evidence", &ctx)?.map(str::to_owned);
    Ok(KpiRuleEdition {
        id: RuleEditionId(id_str.to_owned()),
        kind,
        effective_start,
        effective_end,
        fixture,
        evidence,
    })
}

fn parse_metric_ref(s: &str, field: &str) -> Result<MetricRef, KpiError> {
    MetricRef::new(s).map_err(|_| {
        KpiError::invalid(
            field,
            format!("MetricRef '{s}' must be a non-empty valid key"),
        )
    })
}

fn parse_formula(tbl: &TomlTable, ctx: &str) -> Result<KpiFormula, KpiError> {
    let fctx = format!("{ctx}.formula");
    let kind = require_str(tbl, "kind", &fctx)?;
    match kind {
        "Ratio" => {
            reject_unknown_keys(tbl, &["kind", "num", "den"], &fctx)?;
            let num = parse_metric_ref(require_str(tbl, "num", &fctx)?, &format!("{fctx}.num"))?;
            let den = parse_metric_ref(require_str(tbl, "den", &fctx)?, &format!("{fctx}.den"))?;
            if num == den {
                return Err(KpiError::invalid(
                    format!("{fctx}.den"),
                    "Ratio num and den MetricRefs must be unique within the formula",
                ));
            }
            Ok(KpiFormula::Ratio { num, den })
        }
        "Sum" => {
            reject_unknown_keys(tbl, &["kind", "terms"], &fctx)?;
            let Some(TomlValue::Array(raw)) = tbl.get("terms") else {
                return Err(KpiError::invalid(
                    format!("{fctx}.terms"),
                    "Sum formula requires a string array 'terms'",
                ));
            };
            if raw.is_empty() {
                return Err(KpiError::invalid(
                    format!("{fctx}.terms"),
                    "Sum formula 'terms' must be non-empty",
                ));
            }
            let mut terms = Vec::with_capacity(raw.len());
            let mut seen = BTreeSet::new();
            for (i, v) in raw.iter().enumerate() {
                let TomlValue::Str(s) = v else {
                    return Err(KpiError::invalid(
                        format!("{fctx}.terms[{i}]"),
                        "expected MetricRef string",
                    ));
                };
                let m = parse_metric_ref(s, &format!("{fctx}.terms[{i}]"))?;
                if !seen.insert(m.clone()) {
                    return Err(KpiError::invalid(
                        format!("{fctx}.terms[{i}]"),
                        format!("duplicate MetricRef '{}' in Sum formula", m.0),
                    ));
                }
                terms.push(m);
            }
            Ok(KpiFormula::Sum(terms))
        }
        "Claim" => {
            reject_unknown_keys(tbl, &["kind", "claim"], &fctx)?;
            let claim_s = require_str(tbl, "claim", &fctx)?;
            let claim = parse_claim_ref(claim_s, &format!("{fctx}.claim"))?;
            Ok(KpiFormula::Claim(claim))
        }
        other => Err(KpiError::invalid(
            format!("{fctx}.kind"),
            format!("unknown formula kind '{other}' (expected Ratio, Sum, or Claim)"),
        )),
    }
}

fn parse_per(tbl: &TomlTable, ctx: &str) -> Result<MeasurandId, KpiError> {
    let pctx = format!("{ctx}.per");
    reject_unknown_keys(tbl, &["kind", "method", "bases"], &pctx)?;
    let kind_s = require_str(tbl, "kind", &pctx)?;
    let kind = kind_s.parse::<QuantityKind>().map_err(|_| {
        KpiError::invalid(
            format!("{pctx}.kind"),
            format!("unknown QuantityKind '{kind_s}'"),
        )
    })?;
    let method_s = require_str(tbl, "method", &pctx)?;
    let method = MethodEditionId::new(method_s)
        .map_err(|_| KpiError::invalid(format!("{pctx}.method"), "invalid MethodEditionId"))?;
    let mut bases = BasisSet::new();
    if let Some(raw_bases) = tbl.get("bases") {
        let TomlValue::Array(items) = raw_bases else {
            return Err(KpiError::invalid(
                format!("{pctx}.bases"),
                "expected string array of BasisTag",
            ));
        };
        for (i, item) in items.iter().enumerate() {
            let TomlValue::Str(s) = item else {
                return Err(KpiError::invalid(
                    format!("{pctx}.bases[{i}]"),
                    "expected BasisTag string",
                ));
            };
            let tag = BasisTag::parse(s).map_err(|_| {
                KpiError::invalid(
                    format!("{pctx}.bases[{i}]"),
                    format!("invalid BasisTag '{s}'"),
                )
            })?;
            if !bases.insert(tag) {
                return Err(KpiError::invalid(
                    format!("{pctx}.bases[{i}]"),
                    format!("duplicate BasisTag '{s}'"),
                ));
            }
        }
    }
    MeasurandId::new(kind, method, bases)
        .map_err(|e| KpiError::invalid(pctx, format!("invalid MeasurandId: {e}")))
}

fn parse_basis(tbl: &TomlTable, ctx: &str) -> Result<MoneyBasis, KpiError> {
    let bctx = format!("{ctx}.basis");
    reject_unknown_keys(
        tbl,
        &[
            "level",
            "level_base_micros",
            "level_deflator",
            "tax",
            "tax_entity",
            "tax_regime",
            "financing",
        ],
        &bctx,
    )?;
    let level = match require_str(tbl, "level", &bctx)? {
        "Nominal" => PriceLevel::Nominal,
        "Real" => {
            let base = match tbl.get("level_base_micros") {
                Some(TomlValue::Int(v)) => ForestTime::from_micros(*v),
                _ => {
                    return Err(KpiError::invalid(
                        format!("{bctx}.level_base_micros"),
                        "Real level requires integer level_base_micros",
                    ));
                }
            };
            let deflator_s = require_str(tbl, "level_deflator", &bctx)?;
            let deflator = SourceId::new(deflator_s).map_err(|_| {
                KpiError::invalid(format!("{bctx}.level_deflator"), "invalid SourceId")
            })?;
            PriceLevel::Real { base, deflator }
        }
        other => {
            return Err(KpiError::invalid(
                format!("{bctx}.level"),
                format!("unknown PriceLevel '{other}' (expected Nominal or Real)"),
            ));
        }
    };
    let tax = match require_str(tbl, "tax", &bctx)? {
        "PreTax" => TaxBasis::PreTax,
        "AfterTax" => {
            let entity = require_str(tbl, "tax_entity", &bctx)?;
            if !valid_key(entity) {
                return Err(KpiError::invalid(
                    format!("{bctx}.tax_entity"),
                    "AfterTax tax_entity must be a valid key",
                ));
            }
            let regime = require_str(tbl, "tax_regime", &bctx)?;
            if !valid_key(regime) {
                return Err(KpiError::invalid(
                    format!("{bctx}.tax_regime"),
                    "AfterTax tax_regime must be a valid key",
                ));
            }
            TaxBasis::AfterTax {
                entity: entity.to_owned(),
                regime: RuleEditionId(regime.to_owned()),
            }
        }
        other => {
            return Err(KpiError::invalid(
                format!("{bctx}.tax"),
                format!("unknown TaxBasis '{other}' (expected PreTax or AfterTax)"),
            ));
        }
    };
    let financing = match require_str(tbl, "financing", &bctx)? {
        "Unlevered" => Financing::Unlevered,
        "Levered" => Financing::Levered,
        other => {
            return Err(KpiError::invalid(
                format!("{bctx}.financing"),
                format!("unknown Financing '{other}' (expected Unlevered or Levered)"),
            ));
        }
    };
    Ok(MoneyBasis {
        level,
        tax,
        financing,
    })
}

fn parse_excludes(tbl: &TomlTable, ctx: &str) -> Result<Vec<u8>, KpiError> {
    let ectx = format!("{ctx}.excludes");
    let Some(raw) = tbl.get("excludes") else {
        return Ok(Vec::new());
    };
    let TomlValue::Array(items) = raw else {
        return Err(KpiError::invalid(ectx, "expected integer array"));
    };
    let mut out = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let TomlValue::Int(n) = item else {
            return Err(KpiError::invalid(
                format!("{ectx}[{i}]"),
                "excludes elements must be integers in 1..=9",
            ));
        };
        if !(1..=9).contains(n) {
            return Err(KpiError::invalid(
                format!("{ectx}[{i}]"),
                format!("excludes class {n} outside 1..=9"),
            ));
        }
        let c = *n as u8;
        if let Some(&prev) = out.last()
            && c <= prev
        {
            return Err(KpiError::invalid(
                format!("{ectx}[{i}]"),
                format!("excludes must be strictly ascending and duplicate-free ({prev} then {c})"),
            ));
        }
        out.push(c);
    }
    Ok(out)
}

fn is_growth_to_drain_kpi(id: &str, formula: &KpiFormula) -> bool {
    let id_lc = id.to_ascii_lowercase();
    if id_lc.contains("growth_to_drain")
        || id_lc.contains("drain_growth")
        || id_lc.contains("growth-to-drain")
    {
        return true;
    }
    if let KpiFormula::Ratio { num, den } = formula {
        let n = num.0.to_ascii_lowercase();
        let d = den.0.to_ascii_lowercase();
        if n.contains("growth") && d.contains("drain") {
            return true;
        }
    }
    false
}

fn parse_kpi_def(tbl: &TomlTable, idx: usize) -> Result<KpiDef, KpiError> {
    let ctx = format!("kpi[{idx}]");
    reject_unknown_keys(
        tbl,
        &[
            "id",
            "formula",
            "per",
            "basis",
            "rules_version",
            "excludes",
            "higher_is_better",
            "fixture",
            "evidence",
            "cohort",
        ],
        &ctx,
    )?;
    let id = KpiId::new(require_str(tbl, "id", &ctx)?)?;
    let formula = parse_formula(require_table(tbl, "formula", &ctx)?, &ctx)?;
    let per = parse_per(require_table(tbl, "per", &ctx)?, &ctx)?;
    let basis = match tbl.get("basis") {
        Some(TomlValue::Table(sub)) => Some(parse_basis(sub, &ctx)?),
        Some(_) => {
            return Err(KpiError::invalid(
                format!("{ctx}.basis"),
                "expected [kpi.basis] subtable",
            ));
        }
        None => None,
    };
    let rules_version = match optional_str(tbl, "rules_version", &ctx)? {
        Some(s) => {
            if !valid_key(s) {
                return Err(KpiError::invalid(
                    format!("{ctx}.rules_version"),
                    "rules_version must be a valid key",
                ));
            }
            Some(RuleEditionId(s.to_owned()))
        }
        None => None,
    };
    let excludes = parse_excludes(tbl, &ctx)?;
    let higher_is_better = require_bool(tbl, "higher_is_better", &ctx)?;
    let fixture = optional_bool(tbl, "fixture", &ctx, false)?;
    let evidence = optional_str(tbl, "evidence", &ctx)?.map(str::to_owned);
    let cohort = match optional_str(tbl, "cohort", &ctx)? {
        Some(s) => {
            if !valid_key(s) {
                return Err(KpiError::invalid(
                    format!("{ctx}.cohort"),
                    "cohort must be a valid non-empty key",
                ));
            }
            Some(s.to_owned())
        }
        None => None,
    };
    // Gemini §24: growth-to-drain KPIs must be keyed by product/age cohort; reject aggregate-only rows.
    if is_growth_to_drain_kpi(&id.0, &formula) {
        let valid_cohort = cohort.as_deref().is_some_and(|c| {
            let lc = c.to_ascii_lowercase();
            !matches!(
                lc.as_str(),
                "aggregate" | "all" | "total" | "forest_wide" | "combined"
            )
        });
        if !valid_cohort {
            return Err(KpiError::invalid(
                format!("{ctx}.cohort"),
                "growth-to-drain KPI must be keyed by product/age cohort (aggregate-only G:D rejected)",
            ));
        }
    }
    Ok(KpiDef {
        id,
        formula,
        per,
        basis,
        rules_version,
        excludes,
        higher_is_better,
        fixture,
        evidence,
        cohort,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIPPED_KPIS_TOML: &str = include_str!("../../../../registries/kpis.toml");

    fn load_shipped() -> KpiRegistry {
        KpiRegistry::from_toml_bytes("registries/kpis.toml", SHIPPED_KPIS_TOML.as_bytes())
            .expect("shipped registries/kpis.toml must parse cleanly")
    }

    #[test]
    fn roundtrip_rows_and_digest() {
        let first = load_shipped();
        let emitted = first.to_toml_string();
        let second = KpiRegistry::from_toml_bytes("roundtrip.toml", emitted.as_bytes())
            .expect("round-trip TOML must re-parse cleanly");
        assert_eq!(first, second);
        assert_eq!(first.manifest_digest(), second.manifest_digest());
        for (a, b) in first.kpis().zip(second.kpis()) {
            assert_eq!(a.digest, b.digest);
            assert_eq!(a.digest, kpi_def_digest(&a.def).unwrap());
        }
        for (a, b) in first.rule_editions().zip(second.rule_editions()) {
            assert_eq!(a.digest, b.digest);
            assert_eq!(a.digest, rule_edition_digest(&a.edition).unwrap());
        }
    }

    #[test]
    fn duplicate_ids_rejected() {
        let dup_ed = r#"
[[rule_edition]]
id = "dup-ed"
kind = "Kpi"
effective_start = "2026-01-01"
effective_end = "2026-12-31"

[[rule_edition]]
id = "dup-ed"
kind = "CashBridge"
effective_start = "2026-01-01"
effective_end = "2026-12-31"
"#;
        let err = KpiRegistry::from_toml_bytes("dup_ed.toml", dup_ed.as_bytes()).unwrap_err();
        assert_eq!(err.code, REF_KPI_INVALID);
        assert_eq!(err.exit, 8);

        let dup_kpi = r#"
[[kpi]]
id = "dup.kpi"
excludes = []
higher_is_better = true
[kpi.formula]
kind = "Sum"
terms = ["a"]
[kpi.per]
kind = "Area"
method = "m1"
bases = []
[kpi.basis]
level = "Nominal"
tax = "PreTax"
financing = "Unlevered"

[[kpi]]
id = "dup.kpi"
excludes = []
higher_is_better = false
[kpi.formula]
kind = "Sum"
terms = ["b"]
[kpi.per]
kind = "Area"
method = "m1"
bases = []
[kpi.basis]
level = "Nominal"
tax = "PreTax"
financing = "Unlevered"
"#;
        let err = KpiRegistry::from_toml_bytes("dup_kpi.toml", dup_kpi.as_bytes()).unwrap_err();
        assert_eq!(err.code, REF_KPI_INVALID);
        assert_eq!(err.exit, 8);
    }

    #[test]
    fn unknown_kind_rejected() {
        let bad = r#"
[[rule_edition]]
id = "bad-ed"
kind = "UnknownKind"
effective_start = "2026-01-01"
effective_end = "2026-12-31"
"#;
        let err = KpiRegistry::from_toml_bytes("bad_kind.toml", bad.as_bytes()).unwrap_err();
        assert_eq!(err.code, REF_KPI_INVALID);
    }

    #[test]
    fn start_after_end_rejected() {
        let bad = r#"
[[rule_edition]]
id = "rev-ed"
kind = "Kpi"
effective_start = "2026-12-31"
effective_end = "2026-01-01"
"#;
        let err = KpiRegistry::from_toml_bytes("rev.toml", bad.as_bytes()).unwrap_err();
        assert_eq!(err.code, REF_KPI_INVALID);
    }

    #[test]
    fn civil_end_month_quarter_year() {
        assert_eq!(
            civil_end(PeriodId::month(2028, 2).unwrap()).unwrap(),
            CivilDate::new(2028, 2, 29).unwrap()
        );
        assert_eq!(
            civil_end(PeriodId::quarter(2027, 3).unwrap()).unwrap(),
            CivilDate::new(2027, 9, 30).unwrap()
        );
        assert_eq!(
            civil_end(PeriodId::year(2026)).unwrap(),
            CivilDate::new(2026, 12, 31).unwrap()
        );
    }

    #[test]
    fn fits_inclusive_bounds() {
        let toml = r#"
[[rule_edition]]
id = "win-ed"
kind = "Kpi"
effective_start = "2026-01-31"
effective_end = "2026-03-31"
"#;
        let reg = KpiRegistry::from_toml_bytes("win.toml", toml.as_bytes()).unwrap();
        let ver = RuleEditionId("win-ed".to_owned());
        assert!(
            reg.fits(Some(&ver), KpiRuleKind::Kpi, PeriodId::month(2026, 1).unwrap(), true)
                .is_ok()
        );
        assert!(
            reg.fits(Some(&ver), KpiRuleKind::Kpi, PeriodId::quarter(2026, 1).unwrap(), true)
                .is_ok()
        );
        let err_before = reg
            .fits(Some(&ver), KpiRuleKind::Kpi, PeriodId::month(2025, 12).unwrap(), true)
            .unwrap_err();
        assert_eq!(err_before.code, REF_KPI_RULES_OR_BASIS);
        assert_eq!(err_before.exit, 3);
        let err_after = reg
            .fits(Some(&ver), KpiRuleKind::Kpi, PeriodId::month(2026, 4).unwrap(), true)
            .unwrap_err();
        assert_eq!(err_after.code, REF_KPI_RULES_OR_BASIS);
        assert_eq!(err_after.exit, 3);
    }

    #[test]
    fn kind_mismatch_512() {
        let reg = load_shipped();
        let qoe = RuleEditionId("fixture-qoepack-v1".to_owned());
        let err = reg
            .fits(Some(&qoe), KpiRuleKind::Kpi, PeriodId::year(2026), true)
            .unwrap_err();
        assert_eq!(err.code, REF_KPI_RULES_OR_BASIS);
        assert_eq!(err.exit, 3);
    }

    #[test]
    fn missing_rules_version_512() {
        let reg = load_shipped();
        let rule_free = KpiId("fixture.sawlog_growth_to_drain.sawlog".to_owned());
        assert!(
            reg.evaluate_as_of(&rule_free, KpiRuleKind::Kpi, PeriodId::year(2026), false)
                .is_ok()
        );
        for kind in KpiRuleKind::ALL {
            let err = reg
                .evaluate_as_of(&rule_free, kind, PeriodId::year(2026), true)
                .unwrap_err();
            assert_eq!(err.code, REF_KPI_RULES_OR_BASIS);
            assert_eq!(err.exit, 3);
        }
    }

    #[test]
    fn rules_version_optional_at_load() {
        let reg = load_shipped();
        let free = reg
            .get_kpi(&KpiId("fixture.sawlog_growth_to_drain.sawlog".to_owned()))
            .unwrap();
        assert!(free.def.rules_version.is_none());

        let bad_kind = r#"
[[rule_edition]]
id = "cb-v1"
kind = "CashBridge"
effective_start = "2026-01-01"
effective_end = "2026-12-31"

[[kpi]]
id = "bad.rv.kind"
rules_version = "cb-v1"
excludes = []
higher_is_better = true
[kpi.formula]
kind = "Sum"
terms = ["x"]
[kpi.per]
kind = "Area"
method = "m1"
bases = []
[kpi.basis]
level = "Nominal"
tax = "PreTax"
financing = "Unlevered"
"#;
        let err = KpiRegistry::from_toml_bytes("bad_rv_kind.toml", bad_kind.as_bytes()).unwrap_err();
        assert_eq!(err.code, REF_KPI_INVALID);

        let missing_ed = bad_kind.replace("cb-v1", "nonexistent-v9").replace(
            "id = \"nonexistent-v9\"",
            "id = \"cb-v1\"",
        );
        let err = KpiRegistry::from_toml_bytes("missing_ed.toml", missing_ed.as_bytes()).unwrap_err();
        assert_eq!(err.code, REF_KPI_INVALID);
    }

    #[test]
    fn formula_subtable_kinds() {
        let reg = load_shipped();
        assert!(matches!(
            reg.get_kpi(&KpiId("fixture.sawlog_growth_to_drain.sawlog".to_owned()))
                .unwrap()
                .def
                .formula,
            KpiFormula::Ratio { .. }
        ));
        assert!(matches!(
            reg.get_kpi(&KpiId("fixture.pure_timber_fcf_per_acre".to_owned()))
                .unwrap()
                .def
                .formula,
            KpiFormula::Sum(_)
        ));
        assert!(matches!(
            reg.get_kpi(&KpiId("fixture.winter_operable_share".to_owned()))
                .unwrap()
                .def
                .formula,
            KpiFormula::Claim(_)
        ));

        let unknown_formula = r#"
[[kpi]]
id = "bad.formula"
excludes = []
higher_is_better = true
[kpi.formula]
kind = "Product"
num = "a"
den = "b"
[kpi.per]
kind = "Area"
method = "m1"
bases = []
"#;
        assert_eq!(
            KpiRegistry::from_toml_bytes("unk.toml", unknown_formula.as_bytes())
                .unwrap_err()
                .code,
            REF_KPI_INVALID
        );

        let missing_den = r#"
[[kpi]]
id = "bad.ratio"
excludes = []
higher_is_better = true
[kpi.formula]
kind = "Ratio"
num = "a"
[kpi.per]
kind = "Area"
method = "m1"
bases = []
"#;
        assert_eq!(
            KpiRegistry::from_toml_bytes("miss_den.toml", missing_den.as_bytes())
                .unwrap_err()
                .code,
            REF_KPI_INVALID
        );
    }

    #[test]
    fn metric_ref_nonempty_unique() {
        let empty_ref = r#"
[[kpi]]
id = "bad.empty"
excludes = []
higher_is_better = true
[kpi.formula]
kind = "Sum"
terms = [""]
[kpi.per]
kind = "Area"
method = "m1"
bases = []
"#;
        assert_eq!(
            KpiRegistry::from_toml_bytes("empty.toml", empty_ref.as_bytes())
                .unwrap_err()
                .code,
            REF_KPI_INVALID
        );

        let dup_sum = r#"
[[kpi]]
id = "bad.dupsum"
excludes = []
higher_is_better = true
[kpi.formula]
kind = "Sum"
terms = ["rev", "rev"]
[kpi.per]
kind = "Area"
method = "m1"
bases = []
"#;
        assert_eq!(
            KpiRegistry::from_toml_bytes("dupsum.toml", dup_sum.as_bytes())
                .unwrap_err()
                .code,
            REF_KPI_INVALID
        );
    }

    #[test]
    fn excludes_ascending_in_1_9() {
        let mk = |arr: &str| {
            format!(
                r#"
[[kpi]]
id = "excl.test"
excludes = {arr}
higher_is_better = true
[kpi.formula]
kind = "Sum"
terms = ["a"]
[kpi.per]
kind = "Area"
method = "m1"
bases = []
"#
            )
        };
        let ok = KpiRegistry::from_toml_bytes("ok.toml", mk("[2, 5]").as_bytes()).unwrap();
        assert_eq!(
            ok.get_kpi(&KpiId("excl.test".to_owned()))
                .unwrap()
                .def
                .excludes,
            vec![2, 5]
        );
        for bad in ["[5, 2]", "[2, 2]", "[0]", "[10]"] {
            let err = KpiRegistry::from_toml_bytes("bad.toml", mk(bad).as_bytes()).unwrap_err();
            assert_eq!(err.code, REF_KPI_INVALID, "case {bad} must refuse 218");
        }
    }

    #[test]
    fn per_and_basis_subtables() {
        let doc = r#"
[[kpi]]
id = "subtables.full"
excludes = []
higher_is_better = true
[kpi.formula]
kind = "Sum"
terms = ["fcf"]
[kpi.per]
kind = "Mass"
method = "scale-v1"
bases = ["Green", "OutsideBark"]
[kpi.basis]
level = "Real"
level_base_micros = 1767225600000000
level_deflator = "bls-cpi-u"
tax = "AfterTax"
tax_entity = "pine-opco"
tax_regime = "irc-631a-2026"
financing = "Levered"
"#;
        let reg = KpiRegistry::from_toml_bytes("full.toml", doc.as_bytes()).unwrap();
        let def = &reg.get_kpi(&KpiId("subtables.full".to_owned())).unwrap().def;
        assert_eq!(def.per.kind, QuantityKind::Mass);
        assert_eq!(def.per.method.as_str(), "scale-v1");
        assert!(def.per.bases.contains(&BasisTag::Green));
        assert!(def.per.bases.contains(&BasisTag::OutsideBark));
        let basis = def.basis.as_ref().unwrap();
        assert_eq!(
            basis.level,
            PriceLevel::Real {
                base: ForestTime::from_micros(1_767_225_600_000_000),
                deflator: SourceId("bls-cpi-u".to_owned()),
            }
        );
        assert_eq!(
            basis.tax,
            TaxBasis::AfterTax {
                entity: "pine-opco".to_owned(),
                regime: RuleEditionId("irc-631a-2026".to_owned()),
            }
        );
        assert_eq!(basis.financing, Financing::Levered);
    }

    #[test]
    fn m1_fixture_rows() {
        let reg = load_shipped();
        let kpis: Vec<&HashedKpiRow> = reg.kpis().collect();
        let eds: Vec<&HashedRuleEditionRow> = reg.rule_editions().collect();
        assert_eq!(kpis.len(), 3, "M1 ships exactly one [[kpi]] per formula kind");
        assert_eq!(
            eds.len(),
            3,
            "M1 ships exactly one [[rule_edition]] per KpiRuleKind"
        );
        let formula_kinds: BTreeSet<&str> = kpis.iter().map(|r| r.def.formula.kind_name()).collect();
        assert_eq!(
            formula_kinds,
            BTreeSet::from(["Claim", "Ratio", "Sum"])
        );
        assert!(kpis.iter().all(|r| r.def.fixture && r.def.evidence.as_deref() == Some("U")));
        let rule_kinds: BTreeSet<KpiRuleKind> = eds.iter().map(|r| r.edition.kind).collect();
        assert_eq!(rule_kinds, BTreeSet::from(KpiRuleKind::ALL));
        assert!(eds.iter().all(|r| r.edition.fixture && r.edition.evidence.as_deref() == Some("U")));
    }

    #[test]
    fn missing_basis_512() {
        let no_basis = r#"
[[kpi]]
id = "no.basis"
excludes = []
higher_is_better = true
[kpi.formula]
kind = "Sum"
terms = ["x"]
[kpi.per]
kind = "Area"
method = "m1"
bases = []
"#;
        let reg = KpiRegistry::from_toml_bytes("no_basis.toml", no_basis.as_bytes()).unwrap();
        let err = reg
            .evaluate_as_of(
                &KpiId("no.basis".to_owned()),
                KpiRuleKind::Kpi,
                PeriodId::year(2026),
                false,
            )
            .unwrap_err();
        assert_eq!(err.code, REF_KPI_RULES_OR_BASIS);
        assert_eq!(err.exit, 3);
    }

    #[test]
    fn outside_subset_527() {
        let unquoted_date = r#"
[[rule_edition]]
id = "bad-date"
kind = "Kpi"
effective_start = 2026-01-01
effective_end = "2026-12-31"
"#;
        let err =
            KpiRegistry::from_toml_bytes("date_lit.toml", unquoted_date.as_bytes()).unwrap_err();
        assert_eq!(err.code, REF_KPI_SUBSET);
        assert_eq!(err.exit, 8);

        let inline_tbl = r#"
[[kpi]]
id = "bad.inline"
formula = { kind = "Ratio", num = "a", den = "b" }
excludes = []
higher_is_better = true
"#;
        let err = KpiRegistry::from_toml_bytes("inline.toml", inline_tbl.as_bytes()).unwrap_err();
        assert_eq!(err.code, REF_KPI_SUBSET);
        assert_eq!(err.exit, 8);
    }

    #[test]
    fn aggregate_growth_to_drain_rejected() {
        let agg = r#"
[[kpi]]
id = "forest.growth_to_drain"
excludes = []
higher_is_better = true
cohort = "aggregate"
[kpi.formula]
kind = "Ratio"
num = "total_growth"
den = "total_drain"
[kpi.per]
kind = "Dimensionless"
method = "gd-v1"
bases = []
"#;
        let err = KpiRegistry::from_toml_bytes("agg_gd.toml", agg.as_bytes()).unwrap_err();
        assert_eq!(err.code, REF_KPI_INVALID);
    }

    #[test]
    fn prop_civil_end_is_last_day() {
        for year in [1999u16, 2000, 2024, 2026, 2028, 2100] {
            for m in 1u8..=12 {
                let p = PeriodId::month(year, m).unwrap();
                let end = civil_end(p).unwrap();
                let next = end.checked_add_days(1).unwrap();
                assert_eq!(next.day(), 1);
                if m == 12 {
                    assert_eq!(next.year(), i32::from(year) + 1);
                    assert_eq!(next.month(), 1);
                } else {
                    assert_eq!(next.year(), i32::from(year));
                    assert_eq!(next.month(), m + 1);
                }
            }
            for q in 1u8..=4 {
                let p = PeriodId::quarter(year, q).unwrap();
                let end = civil_end(p).unwrap();
                let next = end.checked_add_days(1).unwrap();
                assert_eq!(next.day(), 1);
                let expected_next_month = if q == 4 { 1 } else { q * 3 + 1 };
                assert_eq!(next.month(), expected_next_month);
            }
            let end_y = civil_end(PeriodId::year(year)).unwrap();
            let next_y = end_y.checked_add_days(1).unwrap();
            assert_eq!(next_y, CivilDate::new(i32::from(year) + 1, 1, 1).unwrap());
        }
    }

    #[test]
    fn prop_fits_monotone_in_window() {
        let starts = [
            "2026-01-01",
            "2026-03-01",
            "2026-06-01",
        ];
        let ends = [
            "2026-06-30",
            "2026-09-30",
            "2026-12-31",
        ];
        let periods = [
            PeriodId::month(2026, 1).unwrap(),
            PeriodId::quarter(2026, 2).unwrap(),
            PeriodId::month(2026, 9).unwrap(),
            PeriodId::year(2026),
        ];
        let ver = RuleEditionId("ed".to_owned());
        for s_narrow in starts {
            for e_narrow in ends {
                if s_narrow > e_narrow {
                    continue;
                }
                let narrow = KpiRegistry::from_toml_bytes(
                    "n.toml",
                    format!(
                        "[[rule_edition]]\nid = \"ed\"\nkind = \"Kpi\"\neffective_start = \"{s_narrow}\"\neffective_end = \"{e_narrow}\"\n"
                    )
                    .as_bytes(),
                )
                .unwrap();
                for s_wide in starts.iter().filter(|&&s| s <= s_narrow) {
                    for e_wide in ends.iter().filter(|&&e| e >= e_narrow) {
                        let wide = KpiRegistry::from_toml_bytes(
                            "w.toml",
                            format!(
                                "[[rule_edition]]\nid = \"ed\"\nkind = \"Kpi\"\neffective_start = \"{s_wide}\"\neffective_end = \"{e_wide}\"\n"
                            )
                            .as_bytes(),
                        )
                        .unwrap();
                        for p in periods {
                            if narrow.fits(Some(&ver), KpiRuleKind::Kpi, p, true).is_ok() {
                                assert!(
                                    wide.fits(Some(&ver), KpiRuleKind::Kpi, p, true).is_ok(),
                                    "widening [{s_narrow},{e_narrow}] -> [{s_wide},{e_wide}] must preserve fit for {p:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
