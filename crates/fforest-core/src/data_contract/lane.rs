//! §33.4 S0 public-data lane persisted DTOs (FMT-DATASRC-1, FMT-CORPUS-1, FMT-COVMASK-1; BD-090).
//!
//! Pure std-only types and strict P-8 canonical JSON codecs shared between the isolated
//! `ingest/` closure and the `main` workspace without any `fsqlite` or `asupersync` type
//! (INV-P7, INV-SUB-1, B1 P-4).

use std::collections::BTreeSet;

use crate::authz::{Label, LabelTier, StatutoryFlag};
use crate::canonical::{
    self, Canonical, Error, Value, hex_bytes, obj, read_hex_bytes, require_fields, variant,
};
use crate::ids::{Digest32, Sha256};
use crate::refusal::{REF_218, REF_527, Refusal};
use crate::registry::{self, Table as TomlTable, Value as TomlValue};
use crate::time::{CivilDate, RecordTime};
use crate::units::ExactQty;

use super::{
    AllowedUse, BanReason, EvidenceMethod, IsolationBoundary, LicenceSet, LicenceTier,
    LicenceTierKey, NativeSupport, NoticeEntry, ProductRecord, RowState, TerrainThresholds,
    Untrusted,
};

fn trimmed_nonempty(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}

fn ref218(where_: &str) -> Refusal {
    Refusal::at(REF_218, where_).expect("owned refusal 218")
}

fn ref527(where_: &str) -> Refusal {
    Refusal::at(REF_527, where_).expect("owned refusal 527")
}

fn read<T: Canonical>(value: &Value, field: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(field)
            .ok_or_else(|| Error::new(0, format!("missing data_contract field {field}")))?,
    )
}

/// Encode any S0 `data_contract` value to P-8 canonical JSON bytes, validating DTO invariants.
///
/// External `Sha256` and internal `Digest32` are distinct types and never convert into one another:
///
/// ```compile_fail
/// use fforest_core::ids::{Digest32, Sha256};
/// fn needs_digest(_: Digest32) {}
/// needs_digest(Sha256([0u8; 32]));
/// ```
///
/// ```compile_fail
/// use fforest_core::ids::{Digest32, Sha256};
/// let _: Digest32 = Digest32::from(Sha256([0u8; 32]));
/// ```
pub fn encode<T: Canonical>(value: &T) -> Result<Vec<u8>, Refusal> {
    canonical::to_bytes(value).map_err(Refusal::from)
}

/// Decode P-8 canonical JSON bytes into an S0 `data_contract` value, refusing non-canonical
/// bytes or semantically invalid records with `FFOREST-REF-218` (exit 8).
pub fn decode<T: Canonical>(bytes: &[u8]) -> Result<T, Refusal> {
    canonical::from_bytes(bytes).map_err(Refusal::from)
}

/// One sorted, unique attribution line inside `NoticeBundle` (FMT-NOTICE-1, §33.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoticeLine {
    pub entry: NoticeEntry,
    pub licence_url: String,
    pub terms_sha256: Sha256,
}

impl NoticeLine {
    pub fn validate(&self) -> Result<(), Refusal> {
        if !trimmed_nonempty(&self.entry.source_id)
            || !trimmed_nonempty(&self.entry.licence_id)
            || !trimmed_nonempty(&self.entry.text)
            || !trimmed_nonempty(&self.licence_url)
        {
            return Err(ref218("data_contract.notice_line"));
        }
        Ok(())
    }
}

impl Canonical for NoticeLine {
    fn to_value(&self) -> Value {
        obj([
            ("entry", self.entry.to_value()),
            ("licence_url", self.licence_url.to_value()),
            ("terms_sha256", self.terms_sha256.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["entry", "licence_url", "terms_sha256"])?;
        let out = Self {
            entry: read(value, "entry")?,
            licence_url: read(value, "licence_url")?,
            terms_sha256: read(value, "terms_sha256")?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid NoticeLine"))?;
        Ok(out)
    }
}

/// FMT-NOTICE-1 JSON map and `NOTICE.txt` SHA-256 digest (§33.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeBundle {
    pub entries: Vec<NoticeLine>,
    pub notice_txt: Sha256,
}

impl NoticeBundle {
    pub fn validate(&self) -> Result<(), Refusal> {
        for line in &self.entries {
            line.validate()?;
        }
        if self.entries.windows(2).any(|w| w[0] >= w[1]) {
            return Err(ref218("data_contract.notice_bundle.entries"));
        }
        Ok(())
    }
}

impl Canonical for NoticeBundle {
    fn to_value(&self) -> Value {
        obj([
            ("entries", self.entries.to_value()),
            ("notice_txt", self.notice_txt.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["entries", "notice_txt"])?;
        let out = Self {
            entries: read(value, "entries")?,
            notice_txt: read(value, "notice_txt")?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid NoticeBundle"))?;
        Ok(out)
    }
}

/// Project build/export policy (`PublicCore` vs `TenantOverlay`; project policy, not a legal finding, §33.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProductPolicy {
    PublicCore,
    TenantOverlay { tenant: String },
}

impl ProductPolicy {
    pub fn validate(&self) -> Result<(), Refusal> {
        if let Self::TenantOverlay { tenant } = self
            && !trimmed_nonempty(tenant)
        {
            return Err(ref218("data_contract.product_policy.tenant"));
        }
        Ok(())
    }
}

impl Canonical for ProductPolicy {
    fn to_value(&self) -> Value {
        match self {
            Self::PublicCore => Value::str("PublicCore"),
            Self::TenantOverlay { tenant } => {
                variant("TenantOverlay", obj([("tenant", tenant.to_value())]))
            }
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if value.as_str() == Some("PublicCore") {
            return Ok(Self::PublicCore);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "invalid ProductPolicy"))?;
        match fields[0].0.as_str() {
            "TenantOverlay" => {
                require_fields(&fields[0].1, &["tenant"])?;
                let out = Self::TenantOverlay {
                    tenant: read(&fields[0].1, "tenant")?,
                };
                out.validate()
                    .map_err(|_| Error::new(0, "invalid ProductPolicy"))?;
                Ok(out)
            }
            _ => Err(Error::new(0, "unknown ProductPolicy variant")),
        }
    }
}

/// Tenant licence entitlement checked at admission and each export (`FFOREST-REF-274`, §33.4).
///
/// Valid on UTC civil date `d` iff `from <= d` and (`until` is `None` or `d <= until`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entitlement {
    pub tenant: String,
    pub contract_sha256: Sha256,
    pub from: CivilDate,
    pub until: Option<CivilDate>,
    pub uses: BTreeSet<AllowedUse>,
}

impl Entitlement {
    pub fn validate(&self) -> Result<(), Refusal> {
        if !trimmed_nonempty(&self.tenant) {
            return Err(ref218("data_contract.entitlement.tenant"));
        }
        if let Some(until) = self.until
            && self.from > until
        {
            return Err(ref218("data_contract.entitlement.window"));
        }
        Ok(())
    }

    /// Inclusive validity check on UTC civil date `d` (`from <= d <= until`).
    pub fn is_valid_on(&self, d: CivilDate) -> bool {
        self.from <= d && self.until.is_none_or(|u| d <= u)
    }
}

impl Canonical for Entitlement {
    fn to_value(&self) -> Value {
        obj([
            ("contract_sha256", self.contract_sha256.to_value()),
            ("from", self.from.to_value()),
            ("tenant", self.tenant.to_value()),
            ("until", self.until.to_value()),
            ("uses", self.uses.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["contract_sha256", "from", "tenant", "until", "uses"])?;
        let out = Self {
            tenant: read(value, "tenant")?,
            contract_sha256: read(value, "contract_sha256")?,
            from: read(value, "from")?,
            until: read(value, "until")?,
            uses: read(value, "uses")?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid Entitlement"))?;
        Ok(out)
    }
}

/// §33.4 Minimum Viable Corpus tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MvcTier {
    Mvc0Wedge,
    Mvc1DualRegion,
    Mvc2PrivateMetrology,
}

impl Canonical for MvcTier {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::Mvc0Wedge => "Mvc0Wedge",
            Self::Mvc1DualRegion => "Mvc1DualRegion",
            Self::Mvc2PrivateMetrology => "Mvc2PrivateMetrology",
        })
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        match value.as_str() {
            Some("Mvc0Wedge") => Ok(Self::Mvc0Wedge),
            Some("Mvc1DualRegion") => Ok(Self::Mvc1DualRegion),
            Some("Mvc2PrivateMetrology") => Ok(Self::Mvc2PrivateMetrology),
            _ => Err(Error::new(0, "invalid MvcTier")),
        }
    }
}

/// FMT-DATASRC-1 mirrored source record (§33.4).
///
/// External bytes (`content_sha256`, `terms_sha256`) use `Sha256`; internal CAS roots
/// (`coverage_mask_ref`) use `Digest32`.
#[derive(Clone, Debug, PartialEq)]
pub struct DataSourceRecord {
    /// `<publisher>.<series>[.<region>].<vintage>`; `--source` uses the unversioned prefix.
    pub source_id: String,
    pub canonical_url: String,
    pub retrieved: RecordTime,
    pub content_sha256: Sha256,
    pub terms_url: String,
    pub terms_sha256: Sha256,
    pub vintage_tag: String,
    pub products: Vec<ProductRecord>,
    /// FMT-COVMASK-1 CAS root; mandatory for IDS/GEDI/SSURGO/NAIP.
    pub coverage_mask_ref: Option<Digest32>,
    pub licence: LicenceTier,
    pub confidentiality: Label,
    pub mvc_tier: MvcTier,
    pub dialect_id: String,
}

impl DataSourceRecord {
    /// `source_id` without its final `.<vintage>` segment (e.g. `ldaf.quarterly.2026q1` -> `ldaf.quarterly`).
    pub fn unversioned_key(&self) -> &str {
        self.source_id
            .rsplit_once('.')
            .map_or(self.source_id.as_str(), |(key, _)| key)
    }

    pub fn validate(&self) -> Result<(), Refusal> {
        for (field, value) in [
            ("source_id", &self.source_id),
            ("canonical_url", &self.canonical_url),
            ("terms_url", &self.terms_url),
            ("vintage_tag", &self.vintage_tag),
            ("dialect_id", &self.dialect_id),
        ] {
            if !trimmed_nonempty(value) {
                return Err(ref218(&format!("data_contract.datasource.{field}")));
            }
        }
        let Some((key, vintage)) = self.source_id.rsplit_once('.') else {
            return Err(ref218("data_contract.datasource.source_id"));
        };
        if key.is_empty() || vintage.is_empty() || key.starts_with('.') || key.ends_with('.') {
            return Err(ref218("data_contract.datasource.source_id"));
        }
        if self.retrieved.lo > self.retrieved.hi {
            return Err(ref218("data_contract.datasource.retrieved"));
        }
        for product in &self.products {
            product.validate()?;
        }
        Ok(())
    }
}

impl Canonical for DataSourceRecord {
    fn to_value(&self) -> Value {
        obj([
            ("canonical_url", self.canonical_url.to_value()),
            ("confidentiality", self.confidentiality.to_value()),
            ("content_sha256", self.content_sha256.to_value()),
            ("coverage_mask_ref", self.coverage_mask_ref.to_value()),
            ("dialect_id", self.dialect_id.to_value()),
            ("licence", self.licence.to_value()),
            ("mvc_tier", self.mvc_tier.to_value()),
            ("products", self.products.to_value()),
            ("retrieved", self.retrieved.to_value()),
            ("source_id", self.source_id.to_value()),
            ("terms_sha256", self.terms_sha256.to_value()),
            ("terms_url", self.terms_url.to_value()),
            ("vintage_tag", self.vintage_tag.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "canonical_url",
                "confidentiality",
                "content_sha256",
                "coverage_mask_ref",
                "dialect_id",
                "licence",
                "mvc_tier",
                "products",
                "retrieved",
                "source_id",
                "terms_sha256",
                "terms_url",
                "vintage_tag",
            ],
        )?;
        let out = Self {
            source_id: read(value, "source_id")?,
            canonical_url: read(value, "canonical_url")?,
            retrieved: read(value, "retrieved")?,
            content_sha256: read(value, "content_sha256")?,
            terms_url: read(value, "terms_url")?,
            terms_sha256: read(value, "terms_sha256")?,
            vintage_tag: read(value, "vintage_tag")?,
            products: read(value, "products")?,
            coverage_mask_ref: read(value, "coverage_mask_ref")?,
            licence: read(value, "licence")?,
            confidentiality: read(value, "confidentiality")?,
            mvc_tier: read(value, "mvc_tier")?,
            dialect_id: read(value, "dialect_id")?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid DataSourceRecord"))?;
        Ok(out)
    }
}

/// One `[[source]]` catalog row of `registries/sources.toml` (FMT-DATASRC-1, B3D-WP-03-01, -87).
#[derive(Clone, Debug, PartialEq)]
pub struct SourceRow {
    /// Unversioned `<publisher>.<series>[.<region>]` key (e.g. `"ldaf.quarterly"`).
    pub key: String,
    pub publisher: String,
    pub canonical_url: String,
    pub terms_url: String,
    pub licence: LicenceTier,
    pub confidentiality: Label,
    pub products: Vec<ProductRecord>,
    pub mvc_tier: Option<MvcTier>,
    pub dialect_id: Option<String>,
    /// Paid source keys this public source stands in for.
    pub proxy_for: Vec<String>,
    pub gotchas: Vec<String>,
}

impl SourceRow {
    pub fn validate(&self) -> Result<(), Refusal> {
        for (field, value) in [
            ("key", &self.key),
            ("publisher", &self.publisher),
            ("canonical_url", &self.canonical_url),
            ("terms_url", &self.terms_url),
        ] {
            if !trimmed_nonempty(value) {
                return Err(ref218(&format!("data_contract.source_row.{field}")));
            }
        }
        if let Some(d) = &self.dialect_id
            && !trimmed_nonempty(d)
        {
            return Err(ref218("data_contract.source_row.dialect_id"));
        }
        for product in &self.products {
            product.validate()?;
        }
        for p in &self.proxy_for {
            if !trimmed_nonempty(p) {
                return Err(ref218("data_contract.source_row.proxy_for"));
            }
        }
        for g in &self.gotchas {
            if !trimmed_nonempty(g) {
                return Err(ref218("data_contract.source_row.gotchas"));
            }
        }
        Ok(())
    }
}

impl Canonical for SourceRow {
    fn to_value(&self) -> Value {
        obj([
            ("canonical_url", self.canonical_url.to_value()),
            ("confidentiality", self.confidentiality.to_value()),
            ("dialect_id", self.dialect_id.to_value()),
            ("gotchas", self.gotchas.to_value()),
            ("key", self.key.to_value()),
            ("licence", self.licence.to_value()),
            ("mvc_tier", self.mvc_tier.to_value()),
            ("products", self.products.to_value()),
            ("proxy_for", self.proxy_for.to_value()),
            ("publisher", self.publisher.to_value()),
            ("terms_url", self.terms_url.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "canonical_url",
                "confidentiality",
                "dialect_id",
                "gotchas",
                "key",
                "licence",
                "mvc_tier",
                "products",
                "proxy_for",
                "publisher",
                "terms_url",
            ],
        )?;
        let out = Self {
            key: read(value, "key")?,
            publisher: read(value, "publisher")?,
            canonical_url: read(value, "canonical_url")?,
            terms_url: read(value, "terms_url")?,
            licence: read(value, "licence")?,
            confidentiality: read(value, "confidentiality")?,
            products: read(value, "products")?,
            mvc_tier: read(value, "mvc_tier")?,
            dialect_id: read(value, "dialect_id")?,
            proxy_for: read(value, "proxy_for")?,
            gotchas: read(value, "gotchas")?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid SourceRow"))?;
        Ok(out)
    }
}

/// FMT-DATASRC-1 mirror fetch receipt written by `fforest-mirror` (and Week-1 stdlib fetcher, §33.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MirrorReceipt {
    pub source_id: String,
    pub tool: String,
    pub argv: Vec<String>,
    pub http_status: u16,
    pub headers_sha256: Sha256,
    pub body_bytes: u64,
    pub content_sha256: Sha256,
    pub terms_sha256: Sha256,
    pub members: Vec<(String, Sha256)>,
    pub retrieved: RecordTime,
}

impl MirrorReceipt {
    pub fn validate(&self) -> Result<(), Refusal> {
        if !trimmed_nonempty(&self.source_id) || !trimmed_nonempty(&self.tool) {
            return Err(ref218("data_contract.mirror_receipt"));
        }
        if self.retrieved.lo > self.retrieved.hi {
            return Err(ref218("data_contract.mirror_receipt.retrieved"));
        }
        if self.members.iter().any(|(name, _)| !trimmed_nonempty(name)) {
            return Err(ref218("data_contract.mirror_receipt.members"));
        }
        Ok(())
    }
}

impl Canonical for MirrorReceipt {
    fn to_value(&self) -> Value {
        let members = Value::Array(
            self.members
                .iter()
                .map(|(name, sha)| Value::Array(vec![name.to_value(), sha.to_value()]))
                .collect(),
        );
        obj([
            ("argv", self.argv.to_value()),
            ("body_bytes", self.body_bytes.to_value()),
            ("content_sha256", self.content_sha256.to_value()),
            ("headers_sha256", self.headers_sha256.to_value()),
            ("http_status", self.http_status.to_value()),
            ("members", members),
            ("retrieved", self.retrieved.to_value()),
            ("source_id", self.source_id.to_value()),
            ("terms_sha256", self.terms_sha256.to_value()),
            ("tool", self.tool.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "argv",
                "body_bytes",
                "content_sha256",
                "headers_sha256",
                "http_status",
                "members",
                "retrieved",
                "source_id",
                "terms_sha256",
                "tool",
            ],
        )?;
        let raw_members = value
            .get("members")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::new(0, "MirrorReceipt.members must be an array"))?;
        let mut members = Vec::with_capacity(raw_members.len());
        for entry in raw_members {
            let pair = entry
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| Error::new(0, "MirrorReceipt.members entry must be [name, sha]"))?;
            members.push((String::from_value(&pair[0])?, Sha256::from_value(&pair[1])?));
        }
        let out = Self {
            source_id: read(value, "source_id")?,
            tool: read(value, "tool")?,
            argv: read(value, "argv")?,
            http_status: read(value, "http_status")?,
            headers_sha256: read(value, "headers_sha256")?,
            body_bytes: read(value, "body_bytes")?,
            content_sha256: read(value, "content_sha256")?,
            terms_sha256: read(value, "terms_sha256")?,
            members,
            retrieved: read(value, "retrieved")?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid MirrorReceipt"))?;
        Ok(out)
    }
}

/// FMT-COVMASK-1: covered polygons of a source product in its native CRS (§33.4, B3D-WP-03-19).
///
/// Outside `covered`, cells are `NotObservable` (coercing them to zero refuses `254`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoverageMask {
    pub source_id: String,
    pub product_id: Option<String>,
    /// Native EPSG code (e.g. `"EPSG:4326"`).
    pub crs: String,
    /// Sorted unique WKT `POLYGON` / `MULTIPOLYGON` geometries in `crs`.
    pub covered: Vec<String>,
}

impl CoverageMask {
    pub fn validate(&self) -> Result<(), Refusal> {
        if !trimmed_nonempty(&self.source_id) || !trimmed_nonempty(&self.crs) {
            return Err(ref218("data_contract.coverage_mask"));
        }
        if let Some(pid) = &self.product_id
            && !trimmed_nonempty(pid)
        {
            return Err(ref218("data_contract.coverage_mask.product_id"));
        }
        if self.covered.iter().any(|wkt| !trimmed_nonempty(wkt)) {
            return Err(ref218("data_contract.coverage_mask.covered"));
        }
        if self.covered.windows(2).any(|w| w[0] >= w[1]) {
            return Err(ref218("data_contract.coverage_mask.covered"));
        }
        Ok(())
    }
}

impl Canonical for CoverageMask {
    fn to_value(&self) -> Value {
        obj([
            ("covered", self.covered.to_value()),
            ("crs", self.crs.to_value()),
            ("product_id", self.product_id.to_value()),
            ("source_id", self.source_id.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["covered", "crs", "product_id", "source_id"])?;
        let out = Self {
            source_id: read(value, "source_id")?,
            product_id: read(value, "product_id")?,
            crs: read(value, "crs")?,
            covered: read(value, "covered")?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid CoverageMask"))?;
        Ok(out)
    }
}

/// Six-field data-lane provenance carried by every envelope (§33.4, §29.6, FMT-ENV-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataLaneProvenance {
    pub synthetic: bool,
    pub mvc_tier: Option<MvcTier>,
    pub license_ceiling: Option<LicenceTierKey>,
    pub confidentiality_join: Label,
    /// SHA-256 of the P-8 `NoticeBundle` JSON.
    pub notice_digest: Option<Sha256>,
    pub coverage_gaps: Vec<Digest32>,
}

impl DataLaneProvenance {
    /// The no-data provenance value: `synthetic: false`, `mvc_tier: None`, `license_ceiling: None`,
    /// bottom `Label::public()`, `notice_digest: None`, `coverage_gaps: []`.
    pub fn empty() -> Self {
        Self {
            synthetic: false,
            mvc_tier: None,
            license_ceiling: None,
            confidentiality_join: Label::public(),
            notice_digest: None,
            coverage_gaps: Vec::new(),
        }
    }

    /// FMT-ENV-1 envelope projection printing the six keys in §33.4 / §29.6 declaration order:
    /// `synthetic`, `mvc_tier`, `license_ceiling`, `confidentiality_join`, `notice_digest`,
    /// `coverage_gaps` (each field value rendered as P-8 canonical JSON).
    pub fn to_envelope_json(&self) -> Result<Vec<u8>, Refusal> {
        let fields: [(&str, Value); 6] = [
            ("synthetic", self.synthetic.to_value()),
            ("mvc_tier", self.mvc_tier.to_value()),
            ("license_ceiling", self.license_ceiling.to_value()),
            ("confidentiality_join", self.confidentiality_join.to_value()),
            ("notice_digest", self.notice_digest.to_value()),
            ("coverage_gaps", self.coverage_gaps.to_value()),
        ];
        let mut out = Vec::new();
        out.push(b'{');
        for (idx, (key, val)) in fields.iter().enumerate() {
            if idx > 0 {
                out.push(b',');
            }
            out.push(b'"');
            out.extend_from_slice(key.as_bytes());
            out.extend_from_slice(b"\":");
            let encoded = canonical::encode(val).map_err(Refusal::from)?;
            out.extend_from_slice(&encoded);
        }
        out.push(b'}');
        Ok(out)
    }
}

impl Canonical for DataLaneProvenance {
    fn to_value(&self) -> Value {
        obj([
            ("confidentiality_join", self.confidentiality_join.to_value()),
            ("coverage_gaps", self.coverage_gaps.to_value()),
            ("license_ceiling", self.license_ceiling.to_value()),
            ("mvc_tier", self.mvc_tier.to_value()),
            ("notice_digest", self.notice_digest.to_value()),
            ("synthetic", self.synthetic.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "confidentiality_join",
                "coverage_gaps",
                "license_ceiling",
                "mvc_tier",
                "notice_digest",
                "synthetic",
            ],
        )?;
        Ok(Self {
            synthetic: read(value, "synthetic")?,
            mvc_tier: read(value, "mvc_tier")?,
            license_ceiling: read(value, "license_ceiling")?,
            confidentiality_join: read(value, "confidentiality_join")?,
            notice_digest: read(value, "notice_digest")?,
            coverage_gaps: read(value, "coverage_gaps")?,
        })
    }
}

/// FMT-CORPUS-1 validation corpus manifest (§33.4, ADR-DATA-10).
#[derive(Clone, Debug, PartialEq)]
pub struct ValidationCorpusManifest {
    pub corpus_id: String,
    pub tier: MvcTier,
    pub synthetic: bool,
    pub sources: Vec<DataSourceRecord>,
    pub licences: LicenceSet,
    /// SHA-256 of the P-8 `NoticeBundle` JSON.
    pub notice_bundle_sha256: Option<Sha256>,
    pub compiled_landbase_digests: Vec<Digest32>,
    pub analog_mill_universe: Option<Digest32>,
    /// Optional FS-2 terrain thresholds; strictly ascending `ground < steep < cable` (else `218`).
    pub terrain_thresholds: Option<TerrainThresholds>,
    /// `FMT-FIAPAIR-1` / `FMT-BCCORPUS-1` roots under the same licence join.
    pub pair_corpora: Vec<Digest32>,
}

impl ValidationCorpusManifest {
    pub fn validate(&self) -> Result<(), Refusal> {
        if !trimmed_nonempty(&self.corpus_id) {
            return Err(ref218("data_contract.corpus_manifest.corpus_id"));
        }
        for src in &self.sources {
            src.validate()?;
            if src.mvc_tier > self.tier {
                return Err(ref218("data_contract.corpus_manifest.source_above_tier"));
            }
        }
        if let Some(tt) = &self.terrain_thresholds {
            tt.validate()?;
        }
        Ok(())
    }
}

impl Canonical for ValidationCorpusManifest {
    fn to_value(&self) -> Value {
        obj([
            ("analog_mill_universe", self.analog_mill_universe.to_value()),
            (
                "compiled_landbase_digests",
                self.compiled_landbase_digests.to_value(),
            ),
            ("corpus_id", self.corpus_id.to_value()),
            ("licences", self.licences.to_value()),
            ("notice_bundle_sha256", self.notice_bundle_sha256.to_value()),
            ("pair_corpora", self.pair_corpora.to_value()),
            ("sources", self.sources.to_value()),
            ("synthetic", self.synthetic.to_value()),
            ("terrain_thresholds", self.terrain_thresholds.to_value()),
            ("tier", self.tier.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "analog_mill_universe",
                "compiled_landbase_digests",
                "corpus_id",
                "licences",
                "notice_bundle_sha256",
                "pair_corpora",
                "sources",
                "synthetic",
                "terrain_thresholds",
                "tier",
            ],
        )?;
        let out = Self {
            corpus_id: read(value, "corpus_id")?,
            tier: read(value, "tier")?,
            synthetic: read(value, "synthetic")?,
            sources: read(value, "sources")?,
            licences: read(value, "licences")?,
            notice_bundle_sha256: read(value, "notice_bundle_sha256")?,
            compiled_landbase_digests: read(value, "compiled_landbase_digests")?,
            analog_mill_universe: read(value, "analog_mill_universe")?,
            terrain_thresholds: read(value, "terrain_thresholds")?,
            pair_corpora: read(value, "pair_corpora")?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid ValidationCorpusManifest"))?;
        Ok(out)
    }
}

/// FMT-DATASRC-1 quarantine report produced by `fforest-ingest::quarantine` and read by `main` (§33.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuarantineReport {
    pub source_id: String,
    pub dialect_id: String,
    pub vendor: String,
    pub version: String,
    pub input_sha256: Sha256,
    pub max_bytes: u64,
    pub max_rows: u64,
    pub rows_read: u64,
    pub rows_emitted: u64,
    pub rows_redacted: u64,
    pub rows_not_observable: u64,
    pub rows_dropped: u64,
    pub notices: Vec<NoticeEntry>,
    pub pii_tokens_detected: u64,
    pub cas_digest: Digest32,
    pub stderr_digest: Option<Digest32>,
    /// True when rows were read via the BD-905 `sqlite3` fallback export (§30.11).
    pub transferred: bool,
}

impl QuarantineReport {
    pub fn validate(&self) -> Result<(), Refusal> {
        for (field, value) in [
            ("source_id", &self.source_id),
            ("dialect_id", &self.dialect_id),
            ("vendor", &self.vendor),
            ("version", &self.version),
        ] {
            if !trimmed_nonempty(value) {
                return Err(ref218(&format!("data_contract.quarantine_report.{field}")));
            }
        }
        Ok(())
    }
}

impl Canonical for QuarantineReport {
    fn to_value(&self) -> Value {
        obj([
            ("cas_digest", self.cas_digest.to_value()),
            ("dialect_id", self.dialect_id.to_value()),
            ("input_sha256", self.input_sha256.to_value()),
            ("max_bytes", self.max_bytes.to_value()),
            ("max_rows", self.max_rows.to_value()),
            ("notices", self.notices.to_value()),
            ("pii_tokens_detected", self.pii_tokens_detected.to_value()),
            ("rows_dropped", self.rows_dropped.to_value()),
            ("rows_emitted", self.rows_emitted.to_value()),
            ("rows_not_observable", self.rows_not_observable.to_value()),
            ("rows_read", self.rows_read.to_value()),
            ("rows_redacted", self.rows_redacted.to_value()),
            ("source_id", self.source_id.to_value()),
            ("stderr_digest", self.stderr_digest.to_value()),
            ("transferred", self.transferred.to_value()),
            ("vendor", self.vendor.to_value()),
            ("version", self.version.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "cas_digest",
                "dialect_id",
                "input_sha256",
                "max_bytes",
                "max_rows",
                "notices",
                "pii_tokens_detected",
                "rows_dropped",
                "rows_emitted",
                "rows_not_observable",
                "rows_read",
                "rows_redacted",
                "source_id",
                "stderr_digest",
                "transferred",
                "vendor",
                "version",
            ],
        )?;
        let out = Self {
            source_id: read(value, "source_id")?,
            dialect_id: read(value, "dialect_id")?,
            vendor: read(value, "vendor")?,
            version: read(value, "version")?,
            input_sha256: read(value, "input_sha256")?,
            max_bytes: read(value, "max_bytes")?,
            max_rows: read(value, "max_rows")?,
            rows_read: read(value, "rows_read")?,
            rows_emitted: read(value, "rows_emitted")?,
            rows_redacted: read(value, "rows_redacted")?,
            rows_not_observable: read(value, "rows_not_observable")?,
            rows_dropped: read(value, "rows_dropped")?,
            notices: read(value, "notices")?,
            pii_tokens_detected: read(value, "pii_tokens_detected")?,
            cas_digest: read(value, "cas_digest")?,
            stderr_digest: read(value, "stderr_digest")?,
            transferred: read(value, "transferred")?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid QuarantineReport"))?;
        Ok(out)
    }
}

/// One typed cell emitted by `ImportQuarantineRegion` (§33.4, B3D-WP-03-55).
///
/// `pii` columns are never emitted. `Real(u64)` carries IEEE-754 bits verbatim; `Bytes` encodes
/// as lowercase hexadecimal in P-8.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EmittedCell {
    Qty(Option<ExactQty>),
    Id(String),
    Time(String),
    Text(Untrusted<String>),
    Real(u64),
    Bytes(Vec<u8>),
}

impl Canonical for EmittedCell {
    fn to_value(&self) -> Value {
        match self {
            Self::Qty(q) => variant("Qty", q.to_value()),
            Self::Id(id) => variant("Id", id.to_value()),
            Self::Time(t) => variant("Time", t.to_value()),
            Self::Text(txt) => variant("Text", txt.to_value()),
            Self::Real(bits) => variant("Real", bits.to_value()),
            Self::Bytes(raw) => variant("Bytes", hex_bytes(raw)),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "EmittedCell must be a one-key variant object"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "Qty" => Ok(Self::Qty(Option::<ExactQty>::from_value(payload)?)),
            "Id" => Ok(Self::Id(String::from_value(payload)?)),
            "Time" => Ok(Self::Time(String::from_value(payload)?)),
            "Text" => Ok(Self::Text(Untrusted::<String>::from_value(payload)?)),
            "Real" => Ok(Self::Real(u64::from_value(payload)?)),
            "Bytes" => Ok(Self::Bytes(read_hex_bytes(payload)?)),
            _ => Err(Error::new(0, "unknown EmittedCell variant")),
        }
    }
}

/// One quarantine-emitted source row (§33.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmittedRow {
    /// Source record number.
    pub row: u64,
    pub state: RowState,
    pub cells: Vec<EmittedCell>,
}

impl Canonical for EmittedRow {
    fn to_value(&self) -> Value {
        obj([
            ("cells", self.cells.to_value()),
            ("row", self.row.to_value()),
            ("state", self.state.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["cells", "row", "state"])?;
        Ok(Self {
            row: read(value, "row")?,
            state: read(value, "state")?,
            cells: read(value, "cells")?,
        })
    }
}

/// FMT-DATASRC-1 single P-8 result line emitted by the `fforest-ingest` binary (§33.7, B3D-WP-03-40).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IngestLeafResult {
    pub leaf: String,
    /// `(FMT id, CAS root)` pairs in staging order.
    pub staged: Vec<(String, Digest32)>,
    pub refusal: Option<Refusal>,
}

impl IngestLeafResult {
    pub fn validate(&self) -> Result<(), Refusal> {
        if !trimmed_nonempty(&self.leaf) {
            return Err(ref218("data_contract.ingest_leaf_result.leaf"));
        }
        if self.staged.iter().any(|(fmt, _)| !trimmed_nonempty(fmt)) {
            return Err(ref218("data_contract.ingest_leaf_result.staged"));
        }
        Ok(())
    }
}

impl Canonical for IngestLeafResult {
    fn to_value(&self) -> Value {
        let staged = Value::Array(
            self.staged
                .iter()
                .map(|(fmt, digest)| Value::Array(vec![fmt.to_value(), digest.to_value()]))
                .collect(),
        );
        obj([
            ("leaf", self.leaf.to_value()),
            ("refusal", self.refusal.to_value()),
            ("staged", staged),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["leaf", "refusal", "staged"])?;
        let raw_staged = value
            .get("staged")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::new(0, "IngestLeafResult.staged must be an array"))?;
        let mut staged = Vec::with_capacity(raw_staged.len());
        for entry in raw_staged {
            let pair = entry
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| Error::new(0, "IngestLeafResult.staged entry must be [fmt, root]"))?;
            staged.push((
                String::from_value(&pair[0])?,
                Digest32::from_value(&pair[1])?,
            ));
        }
        let out = Self {
            leaf: read(value, "leaf")?,
            staged,
            refusal: read(value, "refusal")?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid IngestLeafResult"))?;
        Ok(out)
    }
}

// ---- §30.6 TOML subset decoders (B3D-WP-03-01, B3D-WP-03-20) ----

fn toml_str<'a>(table: &'a TomlTable, key: &str, loc: &str) -> Result<&'a str, Refusal> {
    match table.get(key) {
        Some(TomlValue::Str(s)) => Ok(s.as_str()),
        _ => Err(ref218(loc)),
    }
}

fn toml_opt_str<'a>(table: &'a TomlTable, key: &str, loc: &str) -> Result<Option<&'a str>, Refusal> {
    match table.get(key) {
        None => Ok(None),
        Some(TomlValue::Str(s)) => Ok(Some(s.as_str())),
        _ => Err(ref218(loc)),
    }
}

fn toml_str_vec(table: &TomlTable, key: &str, required: bool, loc: &str) -> Result<Vec<String>, Refusal> {
    match table.get(key) {
        None if !required => Ok(Vec::new()),
        Some(TomlValue::Array(items)) => items
            .iter()
            .map(|v| match v {
                TomlValue::Str(s) => Ok(s.clone()),
                _ => Err(ref218(loc)),
            })
            .collect(),
        _ => Err(ref218(loc)),
    }
}

fn check_allowed_keys(table: &TomlTable, allowed: &[&str], loc: &str) -> Result<(), Refusal> {
    if table
        .entries
        .iter()
        .any(|(k, _)| !allowed.contains(&k.as_str()))
    {
        return Err(ref218(loc));
    }
    Ok(())
}

fn parse_licence_toml(table: &TomlTable) -> Result<LicenceTier, Refusal> {
    let loc = "sources.toml.licence";
    let kind = toml_str(table, "tier", loc)?;
    match kind {
        "T1PublicDomain" => {
            check_allowed_keys(table, &["tier"], loc)?;
            Ok(LicenceTier::T1PublicDomain)
        }
        "T2OpenAttribution" => {
            check_allowed_keys(
                table,
                &["tier", "licence_id", "required_notice", "change_note_required"],
                loc,
            )?;
            let change_note_required = match table.get("change_note_required") {
                Some(TomlValue::Bool(b)) => *b,
                _ => return Err(ref218(loc)),
            };
            Ok(LicenceTier::T2OpenAttribution {
                licence_id: toml_str(table, "licence_id", loc)?.to_owned(),
                required_notice: toml_str(table, "required_notice", loc)?.to_owned(),
                change_note_required,
            })
        }
        "T3IsolatedOrFactsOnly" => {
            check_allowed_keys(table, &["tier", "boundary", "max_verbatim_bytes"], loc)?;
            let boundary = match toml_str(table, "boundary", loc)? {
                "SubprocessOnly" => IsolationBoundary::SubprocessOnly,
                "FactsOnlyNoRawExport" => IsolationBoundary::FactsOnlyNoRawExport,
                "OracleLaneTransferred" => IsolationBoundary::OracleLaneTransferred,
                _ => return Err(ref218(loc)),
            };
            let max_verbatim_bytes = match table.get("max_verbatim_bytes") {
                Some(TomlValue::Int(n)) if *n >= 0 => {
                    usize::try_from(*n).map_err(|_| ref218(loc))?
                }
                _ => return Err(ref218(loc)),
            };
            Ok(LicenceTier::T3IsolatedOrFactsOnly {
                boundary,
                max_verbatim_bytes,
            })
        }
        "T4Banned" => {
            check_allowed_keys(table, &["tier", "reason"], loc)?;
            let reason = match toml_str(table, "reason", loc)? {
                "PaidProprietarySeries" => BanReason::PaidProprietarySeries,
                "TmsRepublishedExtension" => BanReason::TmsRepublishedExtension,
                "ExchangeMarketDataNoLic" => BanReason::ExchangeMarketDataNoLic,
                "ShareAlikeDatabaseTaint" => BanReason::ShareAlikeDatabaseTaint,
                "NonCommercialPlatformTos" => BanReason::NonCommercialPlatformTos,
                "RestrictedProvincialLicence" => BanReason::RestrictedProvincialLicence,
                _ => return Err(ref218(loc)),
            };
            Ok(LicenceTier::T4Banned { reason })
        }
        _ => Err(ref218(loc)),
    }
}

fn parse_confidentiality_toml(table: &TomlTable) -> Result<Label, Refusal> {
    let loc = "sources.toml.confidentiality";
    check_allowed_keys(table, &["tier", "statutory"], loc)?;
    let mut label = Label::public();
    if let Some(tier) = toml_opt_str(table, "tier", loc)? {
        label.tier = match tier {
            "Public" => LabelTier::Public,
            "Internal" => LabelTier::Internal,
            "Venture" => LabelTier::Venture,
            "Mnpi" => LabelTier::Mnpi,
            _ => return Err(ref218(loc)),
        };
    }
    for flag in toml_str_vec(table, "statutory", false, loc)? {
        let parsed = match flag.as_str() {
            "FiaTpoProtected" => StatutoryFlag::FiaTpoProtected,
            "ParcelPiiStripped" => StatutoryFlag::ParcelPiiStripped,
            "RealEntityAnalog" => StatutoryFlag::RealEntityAnalog,
            _ => return Err(ref218(loc)),
        };
        if !label.statutory.insert(parsed) {
            return Err(ref218(loc));
        }
    }
    Ok(label)
}

fn parse_product_toml(table: &TomlTable) -> Result<ProductRecord, Refusal> {
    let loc = "sources.toml.product";
    check_allowed_keys(
        table,
        &[
            "product_id",
            "fields",
            "method",
            "error_model",
            "lineage",
            "native",
        ],
        loc,
    )?;
    let product_id = toml_str(table, "product_id", loc)?.to_owned();
    let fields = toml_str_vec(table, "fields", true, loc)?;
    let method = match toml_str(table, "method", loc)? {
        "DirectMeasurement" => EvidenceMethod::DirectMeasurement,
        "SensorRetrieval" => EvidenceMethod::SensorRetrieval,
        "DesignBasedEstimate" => EvidenceMethod::DesignBasedEstimate,
        "ModelBasedEstimate" => EvidenceMethod::ModelBasedEstimate,
        "Imputation" => EvidenceMethod::Imputation,
        "AdministrativeReport" => EvidenceMethod::AdministrativeReport,
        "Simulation" => EvidenceMethod::Simulation,
        _ => return Err(ref218(loc)),
    };
    let error_model = match toml_opt_str(table, "error_model", loc)? {
        None => None,
        Some(hex) => Some(Digest32::from_hex_full(hex).map_err(|_| ref218(loc))?),
    };
    let mut lineage = BTreeSet::new();
    for id in toml_str_vec(table, "lineage", false, loc)? {
        if !lineage.insert(id) {
            return Err(ref218(loc));
        }
    }
    let native = match table.get("native") {
        None => None,
        Some(TomlValue::Table(nt)) => {
            check_allowed_keys(nt, &["cell_m", "positional_rmse_m"], loc)?;
            let cell_m = match nt.get("cell_m") {
                Some(TomlValue::Float(x)) => *x,
                Some(TomlValue::Int(n)) => *n as f64,
                _ => return Err(ref218(loc)),
            };
            let positional_rmse_m = match nt.get("positional_rmse_m") {
                None => None,
                Some(TomlValue::Float(x)) => Some(*x),
                Some(TomlValue::Int(n)) => Some(*n as f64),
                _ => return Err(ref218(loc)),
            };
            let ns = NativeSupport {
                cell_m,
                positional_rmse_m,
            };
            ns.validate()?;
            Some(ns)
        }
        _ => return Err(ref218(loc)),
    };
    let rec = ProductRecord {
        product_id,
        fields,
        method,
        error_model,
        lineage,
        native,
    };
    rec.validate()?;
    Ok(rec)
}

/// Decode `registries/sources.toml` under the §30.6 TOML subset (B3D-WP-03-01, -02, -20, -87).
///
/// - Syntax outside the §30.6 TOML subset refuses `FFOREST-REF-527` (exit 8).
/// - Missing required key, duplicate `key`, unknown key, any source-level `observation` /
///   `is_observation` key (ADR-DATA-06), or invalid nested enum/field refuses `FFOREST-REF-218` (exit 8).
pub fn decode_sources_toml(bytes: &[u8]) -> Result<Vec<SourceRow>, Refusal> {
    let doc = registry::parse("registries/sources.toml", bytes)
        .map_err(|_| ref527("sources.toml.subset"))?;
    check_allowed_keys(&doc.root, &["source"], "sources.toml.root")?;
    let Some(TomlValue::Array(rows)) = doc.root.get("source") else {
        return Err(ref218("sources.toml.source"));
    };
    let mut seen_keys = BTreeSet::new();
    let mut out = Vec::with_capacity(rows.len());
    for item in rows {
        let TomlValue::Table(table) = item else {
            return Err(ref218("sources.toml.row"));
        };
        if table.get("observation").is_some() || table.get("is_observation").is_some() {
            return Err(ref218("sources.toml.observation_forbidden"));
        }
        check_allowed_keys(
            table,
            &[
                "key",
                "publisher",
                "canonical_url",
                "terms_url",
                "licence",
                "confidentiality",
                "product",
                "mvc_tier",
                "dialect_id",
                "proxy_for",
                "gotchas",
            ],
            "sources.toml.row_keys",
        )?;
        let key = toml_str(table, "key", "sources.toml.key")?.to_owned();
        if !seen_keys.insert(key.clone()) {
            return Err(ref218("sources.toml.duplicate_key"));
        }
        let publisher = toml_str(table, "publisher", "sources.toml.publisher")?.to_owned();
        let canonical_url =
            toml_str(table, "canonical_url", "sources.toml.canonical_url")?.to_owned();
        let terms_url = toml_str(table, "terms_url", "sources.toml.terms_url")?.to_owned();
        let licence = match table.get("licence") {
            Some(TomlValue::Table(lt)) => parse_licence_toml(lt)?,
            _ => return Err(ref218("sources.toml.licence")),
        };
        let confidentiality = match table.get("confidentiality") {
            None => Label::public(),
            Some(TomlValue::Table(ct)) => parse_confidentiality_toml(ct)?,
            _ => return Err(ref218("sources.toml.confidentiality")),
        };
        let products = match table.get("product") {
            None => Vec::new(),
            Some(TomlValue::Array(items)) => items
                .iter()
                .map(|p| match p {
                    TomlValue::Table(pt) => parse_product_toml(pt),
                    _ => Err(ref218("sources.toml.product")),
                })
                .collect::<Result<Vec<_>, _>>()?,
            _ => return Err(ref218("sources.toml.product")),
        };
        let mvc_tier = match toml_opt_str(table, "mvc_tier", "sources.toml.mvc_tier")? {
            None => None,
            Some("Mvc0Wedge") => Some(MvcTier::Mvc0Wedge),
            Some("Mvc1DualRegion") => Some(MvcTier::Mvc1DualRegion),
            Some("Mvc2PrivateMetrology") => Some(MvcTier::Mvc2PrivateMetrology),
            Some(_) => return Err(ref218("sources.toml.mvc_tier")),
        };
        let dialect_id =
            toml_opt_str(table, "dialect_id", "sources.toml.dialect_id")?.map(str::to_owned);
        let proxy_for = toml_str_vec(table, "proxy_for", false, "sources.toml.proxy_for")?;
        let gotchas = toml_str_vec(table, "gotchas", false, "sources.toml.gotchas")?;
        let row = SourceRow {
            key,
            publisher,
            canonical_url,
            terms_url,
            licence,
            confidentiality,
            products,
            mvc_tier,
            dialect_id,
            proxy_for,
            gotchas,
        };
        row.validate()?;
        out.push(row);
    }
    Ok(out)
}

/// Decode a single FS-2 `TerrainThresholds` TOML table under the §30.6 TOML subset (B3D-WP-03-20).
///
/// Syntax outside §30.6 refuses `527`; missing/unknown keys or non-strictly-ascending
/// `max_slope_permille` refuse `FFOREST-REF-218` (exit 8).
pub fn decode_terrain_thresholds_toml(bytes: &[u8]) -> Result<TerrainThresholds, Refusal> {
    let doc = registry::parse("terrain_thresholds.toml", bytes)
        .map_err(|_| ref527("terrain_thresholds.toml.subset"))?;
    check_allowed_keys(
        &doc.root,
        &["region", "edition", "max_slope_permille"],
        "terrain_thresholds.toml.keys",
    )?;
    let region = toml_str(&doc.root, "region", "terrain_thresholds.toml.region")?.to_owned();
    let edition = toml_str(&doc.root, "edition", "terrain_thresholds.toml.edition")?.to_owned();
    let Some(TomlValue::Array(arr)) = doc.root.get("max_slope_permille") else {
        return Err(ref218("terrain_thresholds.toml.max_slope_permille"));
    };
    if arr.len() != 3 {
        return Err(ref218("terrain_thresholds.toml.max_slope_permille"));
    }
    let mut slopes = [0_u16; 3];
    for (slot, item) in slopes.iter_mut().zip(arr) {
        match item {
            TomlValue::Int(n) => {
                *slot = u16::try_from(*n)
                    .map_err(|_| ref218("terrain_thresholds.toml.max_slope_permille"))?;
            }
            _ => return Err(ref218("terrain_thresholds.toml.max_slope_permille")),
        }
    }
    let tt = TerrainThresholds {
        region,
        edition,
        max_slope_permille: slopes,
    };
    tt.validate()?;
    Ok(tt)
}
