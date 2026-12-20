//! §33.8 M0 Week-1 auction, appraisal-manual, and declared MVC-0 driver admission plus the
//! `FMT-PRESALE-1` pre-sale package snapshotter & header classifier (`BD-104`, ingest closure,
//! layer V, ADR-DATA-01, ADR-DATA-04, B3D-WP-03-01, -13, -31, -37, -42, -81, -88, B3D-WP-08-67).
//!
//! Confinement invariants:
//! - Never spawns OS subprocesses directly (`check-caps`): PDF text extraction goes
//!   through [`PdfTextExtractor`] checked against its pinned `FF-ORA` `OraclePin` (`526/6`).
//! - Never reads wall-clock or monotonic system timers directly.
//! - Protected/T3 raw bytes (`wadnr.auction_results`, `prism.800m`, and unverified-terms sources)
//!   stay strictly under `custody/`; `mirror/` holds only receipts and locators. Mirror-role
//!   operations refuse `FFOREST-REF-330` (exit 7) with zero bytes staged for agent callers.
//! - `fred.houst` is strictly comparison-only and can never be selected as a forecast resolver.
//! - `bcgov.iam` and `bcgov.cam` remain distinct `source_id`s; unverified BCTS bulk CSV and
//!   discontinued `bls.ppi_wpu0811` stay `Pending/268` with zero stand-in substitution.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::authz::Label;
use fforest_core::canonical;
use fforest_core::data_contract::{
    DataSourceRecord, EvidenceMethod, IsolationBoundary, LicenceTier, MirrorReceipt, MvcTier,
    PresaleManifest, ProductRecord, SourceRow, decode_sources_toml,
};
use fforest_core::ids::{PersonId, Principal, ReleaseId, RoleId, Sha256, SnapshotId, SourceId};
use fforest_core::refusal::{REF_218, REF_260, REF_261, REF_268, REF_527, REF_553, Refusal};
use fforest_core::registry::{self, Value as TomlValue};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::{ForestTime, RecordTime, VintageRef};

use crate::confidentiality::normalize_line_nfkc;
use crate::mirror::{ManifestRow, OraclePin, mirror_role_check_uids};
use crate::sources::southern_prices::{PdfTextExtractor, check_pdf_pin};

/// Candidate `FMT-UNITS-1` unit IDs proposed for `BD-104` (append-only after `BD-103` IDs 31..33).
pub const UNIT_USD_PER_MBF: u32 = 34;
pub const UNIT_CAD_PER_M3: u32 = 35;

/// Unversioned source keys mandated by `B3D-WP-03-42` inside the declared MVC-0 driver set.
pub const REQUIRED_DECLARED_DRIVERS_42: &[&str] = &[
    "epa.frs_echo",
    "eia.63c",
    "census.cbp",
    "woody.cogen",
];

/// Canonical unversioned keys for key `BD-104` series.
pub const WA_DNR_KEY: &str = "wadnr.auction_results";
pub const BCTS_KEY: &str = "bcgov.bcts";
pub const BCTS_BULK_CSV_KEY: &str = "bcgov.bcts_bulk_csv";
pub const BC_IAM_KEY: &str = "bcgov.iam";
pub const BC_CAM_KEY: &str = "bcgov.cam";
pub const BLS_WPU0811_KEY: &str = "bls.ppi_wpu0811";
pub const CENSUS_NRC_KEY: &str = "census.nrc";
pub const CENSUS_BPS_KEY: &str = "census.bps";
pub const FRED_HOUST_KEY: &str = "fred.houst";
pub const BT23_KEY: &str = "ornl.bt23";
pub const DAYMET_KEY: &str = "ornl.daymet";
pub const PRISM_KEY: &str = "prism.800m";
pub const EIA_DIESEL_KEY: &str = "eia.diesel";

/// `FMT-UNITS-1` unit rows for `USD/MBF` (WA DNR) and `CAD/m³` (BCTS) without conversion factors.
pub const AUCTION_UNITS_TOML: &str = r#"
[[unit]]
id = 34
dimension = "Price"
bases = []

[[unit]]
id = 35
dimension = "Price"
bases = []
"#;

/// Canonical `FMT-DATASRC-1` `[[source]]` rows (`registries/sources.toml` schema, `B3D-WP-03-01`,
/// `-42`) covering every table source of `BD-104` (including `bcgov.cam`, `fred.houst`,
/// `epa.frs_echo`, `eia.63c`, `census.cbp`, `woody.cogen`).
pub const AUCTION_DRIVER_SOURCES_TOML: &str = r#"
[[source]]
key = "wadnr.auction_results"
publisher = "Washington Department of Natural Resources"
canonical_url = "https://dnr.wa.gov/product-sales-and-leasing/timber-sales/timber-auction-packets/timber-auction-results"
terms_url = "https://dnr.wa.gov/product-sales-and-leasing/timber-sales/timber-auction-packets/timber-auction-results"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["T3 facts-only until release terms establish T2", "Preserve USD/MBF as released and record no-bid outcomes"]

[source.licence]
tier = "T3IsolatedOrFactsOnly"
boundary = "FactsOnlyNoRawExport"
max_verbatim_bytes = 0

[[source]]
key = "bcgov.bcts"
publisher = "BC Timber Sales"
canonical_url = "https://www2.gov.bc.ca/gov/content/industry/forestry/bc-timber-sales"
terms_url = "https://www2.gov.bc.ca/gov/content/data/open-data/open-government-licence-bc"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["OGL-BC (T2)", "Upset censors no-bids and ~30% single-bidder (C062)", "Bulk CSV export [U] stays Pending/268"]

[source.licence]
tier = "T2OpenAttribution"
licence_id = "OGL-BC"
required_notice = "Contains information licensed under the Open Government Licence - British Columbia."
change_note_required = false

[[source]]
key = "bcgov.iam"
publisher = "Government of British Columbia"
canonical_url = "https://www2.gov.bc.ca/assets/gov/farming-natural-resources-and-industry/forestry/timber-pricing/interior-timber-pricing/interior-appraisal-manual/iam_2026_master_b.pdf"
terms_url = "https://www2.gov.bc.ca/gov/content/data/open-data/open-government-licence-bc"
mvc_tier = "Mvc0Wedge"
proxy_for = ["forest2market"]
gotchas = ["Interior Appraisal Manual (IAM != CAM)"]

[source.licence]
tier = "T2OpenAttribution"
licence_id = "OGL-BC"
required_notice = "Contains information licensed under the Open Government Licence - British Columbia."
change_note_required = false

[[source]]
key = "bcgov.cam"
publisher = "Government of British Columbia"
canonical_url = "https://www2.gov.bc.ca/gov/content/industry/forestry/competitive-forest-industry/timber-pricing/coast-timber-pricing/coast-appraisal-manual-and-amendments"
terms_url = "https://www2.gov.bc.ca/gov/content/data/open-data/open-government-licence-bc"
mvc_tier = "Mvc1DualRegion"
proxy_for = ["forest2market"]
gotchas = ["Coast Appraisal Manual kept separate from IAM"]

[source.licence]
tier = "T2OpenAttribution"
licence_id = "OGL-BC"
required_notice = "Contains information licensed under the Open Government Licence - British Columbia."
change_note_required = false

[[source]]
key = "bls.ppi_wpu0811"
publisher = "U.S. Bureau of Labor Statistics"
canonical_url = "https://data.bls.gov/timeseries/WPU0811"
terms_url = "https://www.bls.gov/opub/copyright-information.htm"
mvc_tier = "Mvc0Wedge"
proxy_for = ["random.lengths"]
gotchas = ["4-mo preliminary revision window", "Index != transaction price; verify active after BLS cuts notice"]

[source.licence]
tier = "T1PublicDomain"

[[source]]
key = "census.nrc"
publisher = "U.S. Census Bureau"
canonical_url = "https://www.census.gov/construction/nrc/"
terms_url = "https://www.census.gov/about/policies/open-gov/open-data.html"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["First release pinned at census.gov; FRED cross-check only"]

[source.licence]
tier = "T1PublicDomain"

[[source]]
key = "census.bps"
publisher = "U.S. Census Bureau"
canonical_url = "https://www.census.gov/construction/bps/"
terms_url = "https://www.census.gov/about/policies/open-gov/open-data.html"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["Building Permits Survey pinned at census.gov; revision schedule [U]"]

[source.licence]
tier = "T1PublicDomain"

[[source]]
key = "fred.houst"
publisher = "Federal Reserve Bank of St. Louis"
canonical_url = "https://fred.stlouisfed.org/series/HOUST"
terms_url = "https://fred.stlouisfed.org/legal/"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["Comparison-only cross-check; never resolves a forecast (INV-P4)"]

[source.licence]
tier = "T3IsolatedOrFactsOnly"
boundary = "FactsOnlyNoRawExport"
max_verbatim_bytes = 0

[[source]]
key = "ornl.bt23"
publisher = "U.S. Department of Energy / ORNL BioenergyKDF"
canonical_url = "https://bioenergykdf.ornl.gov/bt23-forestry-download"
terms_url = "https://bioenergykdf.ornl.gov/bt23-forestry-download"
mvc_tier = "Mvc0Wedge"
proxy_for = ["forest2market"]
gotchas = ["Modelled supply/cost (ModelBasedEstimate)"]

[source.licence]
tier = "T1PublicDomain"

[[source]]
key = "ornl.daymet"
publisher = "ORNL DAAC"
canonical_url = "https://daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2129"
terms_url = "https://daac.ornl.gov/citation_policy.html"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["Daymet V4 R1 1 km NA 1980-2025; PR extent [U]"]

[source.licence]
tier = "T1PublicDomain"

[[source]]
key = "prism.800m"
publisher = "PRISM Climate Group, Oregon State University"
canonical_url = "https://prism.oregonstate.edu"
terms_url = "https://prism.oregonstate.edu/terms/"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["Free since 2025-03; T3 pending raw redistribution terms"]

[source.licence]
tier = "T3IsolatedOrFactsOnly"
boundary = "FactsOnlyNoRawExport"
max_verbatim_bytes = 0

[[source]]
key = "eia.diesel"
publisher = "U.S. Energy Information Administration"
canonical_url = "https://www.eia.gov/petroleum/gasdiesel/"
terms_url = "https://www.eia.gov/about/copyrights_reuse.php"
mvc_tier = "Mvc0Wedge"
proxy_for = ["forest2market"]
gotchas = ["Weekly retail on-highway diesel PADD 3; revised (FirstPublicationHashed)"]

[source.licence]
tier = "T1PublicDomain"

[[source]]
key = "epa.frs_echo"
publisher = "U.S. Environmental Protection Agency"
canonical_url = "https://www.epa.gov/frs"
terms_url = "https://www.epa.gov/web-policies-and-procedures"
mvc_tier = "Mvc0Wedge"
proxy_for = ["forisk.mill.db"]
gotchas = ["NAICS 321/322 facilities; closed mills linger in FRS (E262)"]

[source.licence]
tier = "T1PublicDomain"

[[source]]
key = "eia.63c"
publisher = "U.S. Energy Information Administration"
canonical_url = "https://www.eia.gov/biofuels/biomass/"
terms_url = "https://www.eia.gov/about/copyrights_reuse.php"
mvc_tier = "Mvc0Wedge"
proxy_for = ["forisk.mill.db"]
gotchas = ["Monthly EIA-63C covers reporting pellet plants only"]

[source.licence]
tier = "T1PublicDomain"

[[source]]
key = "census.cbp"
publisher = "U.S. Census Bureau"
canonical_url = "https://www.census.gov/programs-surveys/cbp/technical-documentation/methodology.html"
terms_url = "https://www.census.gov/about/policies/open-gov/open-data.html"
mvc_tier = "Mvc0Wedge"
proxy_for = ["forisk.mill.db"]
gotchas = ["Annual county CBP small-cell redactions != zero or county cap"]

[source.licence]
tier = "T1PublicDomain"

[[source]]
key = "woody.cogen"
publisher = "Data Lead declared woody co-generation facility list"
canonical_url = "https://example.invalid/owner-manifest-url-required"
terms_url = "https://example.invalid/owner-terms-url-required"
mvc_tier = "Mvc0Wedge"
proxy_for = ["forisk.mill.db"]
gotchas = ["Exact publisher URL and release named by Data Lead in m0_week1_mirror.toml (B3D-WP-03-42)"]

[source.licence]
tier = "T3IsolatedOrFactsOnly"
boundary = "FactsOnlyNoRawExport"
max_verbatim_bytes = 0
"#;

/// Decode `AUCTION_DRIVER_SOURCES_TOML` via S0 `decode_sources_toml`.
pub fn canonical_auction_driver_source_rows() -> Result<Vec<SourceRow>, Refusal> {
    decode_sources_toml(AUCTION_DRIVER_SOURCES_TOML.as_bytes())
}

// ----------------------------------------------------------------------------- FMT-PRESALE-1

/// Volume-table breakdown axis (`B3D-WP-03-88`).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PresaleBreakdown {
    Species,
    Grade,
}

impl PresaleBreakdown {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Species => "species",
            Self::Grade => "grade",
        }
    }

    fn parse(s: &str) -> Result<Self, Refusal> {
        match s {
            "species" => Ok(Self::Species),
            "grade" => Ok(Self::Grade),
            _ => Err(r218("presale_headers.breakdown")),
        }
    }
}

/// Match classification of a `registries/presale_headers.toml` row (`B3D-WP-03-88`).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PresaleHeaderKind {
    Qualifies,
    Ambiguous,
}

impl PresaleHeaderKind {
    fn parse(s: &str) -> Result<Self, Refusal> {
        match s {
            "qualifies" => Ok(Self::Qualifies),
            "ambiguous" => Ok(Self::Ambiguous),
            _ => Err(r218("presale_headers.kind")),
        }
    }
}

/// One `[[header]]` row of `registries/presale_headers.toml`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PresaleHeaderRow {
    pub source_id: String,
    pub breakdown: PresaleBreakdown,
    pub kind: PresaleHeaderKind,
    pub header: String,
    pub normalized_header: String,
}

/// Parsed `registries/presale_headers.toml` plus exact SHA-256 of the raw registry bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PresaleHeaderRegistry {
    pub rows: Vec<PresaleHeaderRow>,
    pub patterns_sha256: Sha256,
}

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("ref 218")
}

fn r527(loc: &str) -> Refusal {
    Refusal::at(REF_527, loc).expect("ref 527")
}

/// Parse `registries/presale_headers.toml` strictly under the §30.6 TOML subset (`527` outside
/// subset; `218` on unknown key, bad enum, empty field, or duplicate `(source_id, header)`).
pub fn parse_presale_headers_toml(
    file: &str,
    bytes: &[u8],
) -> Result<PresaleHeaderRegistry, Refusal> {
    let doc = registry::parse(file, bytes).map_err(|_| r527("presale_headers.toml_subset"))?;
    for (k, _) in &doc.root.entries {
        if k != "header" {
            return Err(r218("presale_headers.unknown_root_key"));
        }
    }
    let patterns_sha256 = sha256(bytes);
    let Some(val) = doc.root.get("header") else {
        return Ok(PresaleHeaderRegistry {
            rows: Vec::new(),
            patterns_sha256,
        });
    };
    let TomlValue::Array(items) = val else {
        return Err(r218("presale_headers.header_not_array"));
    };

    let mut rows = Vec::with_capacity(items.len());
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    for item in items {
        let TomlValue::Table(tbl) = item else {
            return Err(r218("presale_headers.row_not_table"));
        };
        for (k, _) in &tbl.entries {
            if !matches!(k.as_str(), "source_id" | "breakdown" | "kind" | "header") {
                return Err(r218("presale_headers.unknown_row_key"));
            }
        }
        let source_id = req_str(tbl, "source_id", "presale_headers.source_id")?;
        let breakdown =
            PresaleBreakdown::parse(&req_str(tbl, "breakdown", "presale_headers.breakdown")?)?;
        let kind = PresaleHeaderKind::parse(&req_str(tbl, "kind", "presale_headers.kind")?)?;
        let header = req_str(tbl, "header", "presale_headers.header")?;
        let normalized_header = normalize_line_nfkc(&header);
        if normalized_header.is_empty() {
            return Err(r218("presale_headers.empty_normalized_header"));
        }
        if !seen.insert((source_id.clone(), header.clone())) {
            return Err(r218("presale_headers.duplicate_source_header"));
        }
        rows.push(PresaleHeaderRow {
            source_id,
            breakdown,
            kind,
            header,
            normalized_header,
        });
    }
    Ok(PresaleHeaderRegistry {
        rows,
        patterns_sha256,
    })
}

fn req_str(tbl: &registry::Table, key: &str, loc: &str) -> Result<String, Refusal> {
    match tbl.get(key) {
        Some(TomlValue::Str(s)) if !s.trim().is_empty() => Ok(s.clone()),
        _ => Err(r218(loc)),
    }
}

/// Optional `OPEN-FCST-3` owners' decision override for ambiguous-only packages (`B3D-WP-03-88`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OpenFcst3Overrides {
    /// `(source_id, package)` -> owner decision saying ambiguous package qualifies.
    pub qualifying_packages: BTreeSet<(String, String)>,
}

/// Input describing one WA DNR (`BD-115` raw capture) or BCTS pre-sale PDF package.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PresalePackageInput<'a> {
    pub source_id: &'a str,
    pub package: &'a str,
    pub sale_date: &'a str,
    pub release: &'a str,
    pub published: RecordTime,
    pub fetched: ForestTime,
    pub terms_sha256: Sha256,
    pub operator_person: &'a str,
    pub pdf_bytes: &'a [u8],
    pub is_mirror_role: bool,
}

/// Staged pre-sale classification output (unwitnessed `Snapshot`, `SnapshotId`, `PresaleManifest`,
/// canonical P-8 bytes, and paired PDF / `pdftotext` digests).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StagedPresaleResult {
    pub snapshot: Snapshot,
    pub snapshot_id: SnapshotId,
    pub snapshot_p8: Vec<u8>,
    pub pdf_sha256: Sha256,
    pub manifest: PresaleManifest,
    pub manifest_p8: Vec<u8>,
}

/// Pure `FMT-PRESALE-1` classifier over an explicit `SnapshotId` and optional extracted text bytes
/// (`Ok(bytes)` for extraction output, `Err(reason)` for extraction failure).
pub fn build_presale_manifest(
    source_id: &str,
    package: &str,
    sale_date: &str,
    snapshot_id: SnapshotId,
    extracted_text: Result<&[u8], &str>,
    registry: &PresaleHeaderRegistry,
    overrides: &OpenFcst3Overrides,
) -> Result<PresaleManifest, Refusal> {
    let manifest = match extracted_text {
        Err(reason) => PresaleManifest {
            source_id: source_id.to_owned(),
            package: package.to_owned(),
            sale_date: sale_date.to_owned(),
            snapshot: snapshot_id,
            text_sha256: None,
            patterns_sha256: registry.patterns_sha256,
            breakdowns: Vec::new(),
            qualifying: false,
            review: false,
            reason: Some(reason.to_owned()),
        },
        Ok(raw_text) => {
            let t_sha = sha256(raw_text);
            let Ok(text) = std::str::from_utf8(raw_text) else {
                let m = PresaleManifest {
                    source_id: source_id.to_owned(),
                    package: package.to_owned(),
                    sale_date: sale_date.to_owned(),
                    snapshot: snapshot_id,
                    text_sha256: Some(t_sha),
                    patterns_sha256: registry.patterns_sha256,
                    breakdowns: Vec::new(),
                    qualifying: false,
                    review: false,
                    reason: Some("non_utf8_extraction".to_owned()),
                };
                m.validate()?;
                return Ok(m);
            };
            let norm_lines: Vec<String> = text
                .lines()
                .map(normalize_line_nfkc)
                .filter(|l| !l.is_empty())
                .collect();
            if norm_lines.is_empty() {
                let m = PresaleManifest {
                    source_id: source_id.to_owned(),
                    package: package.to_owned(),
                    sale_date: sale_date.to_owned(),
                    snapshot: snapshot_id,
                    text_sha256: Some(t_sha),
                    patterns_sha256: registry.patterns_sha256,
                    breakdowns: Vec::new(),
                    qualifying: false,
                    review: false,
                    reason: Some("empty_extraction".to_owned()),
                };
                m.validate()?;
                return Ok(m);
            }

            let mut matched_qualifies: BTreeSet<String> = BTreeSet::new();
            let mut saw_ambiguous = false;
            for h in registry.rows.iter().filter(|r| r.source_id == source_id) {
                if norm_lines.iter().any(|line| line.contains(&h.normalized_header)) {
                    match h.kind {
                        PresaleHeaderKind::Qualifies => {
                            matched_qualifies.insert(h.breakdown.as_str().to_owned());
                        }
                        PresaleHeaderKind::Ambiguous => {
                            saw_ambiguous = true;
                        }
                    }
                }
            }

            let breakdowns: Vec<String> = matched_qualifies.into_iter().collect();
            let (qualifying, review) = if !breakdowns.is_empty() {
                (true, false)
            } else if saw_ambiguous {
                let overridden = overrides
                    .qualifying_packages
                    .contains(&(source_id.to_owned(), package.to_owned()));
                (overridden, true)
            } else {
                (false, false)
            };

            PresaleManifest {
                source_id: source_id.to_owned(),
                package: package.to_owned(),
                sale_date: sale_date.to_owned(),
                snapshot: snapshot_id,
                text_sha256: Some(t_sha),
                patterns_sha256: registry.patterns_sha256,
                breakdowns,
                qualifying,
                review,
                reason: None,
            }
        }
    };
    manifest.validate()?;
    Ok(manifest)
}

/// Snapshot and classify one WA DNR (`BD-115` raw capture) or BCTS pre-sale package as the
/// `fforest-mirror` role (`REF_330` exit 7 with zero bytes staged for agent callers).
pub fn stage_and_classify_presale(
    input: &PresalePackageInput<'_>,
    extractor: &dyn PdfTextExtractor,
    pdftotext_pin: &OraclePin,
    headers: &PresaleHeaderRegistry,
    overrides: &OpenFcst3Overrides,
) -> Result<StagedPresaleResult, Refusal> {
    if !input.is_mirror_role {
        mirror_role_check_uids(None, 0)?;
    }
    check_pdf_pin(extractor, pdftotext_pin)?;
    let pdf_sha256 = sha256(input.pdf_bytes);
    let src_id = SourceId::new(input.source_id).map_err(|_| r218("presale.source_id"))?;
    let snapshot = Snapshot::new(
        src_id.clone(),
        VintageRef {
            source: src_id,
            tag: input.release.to_owned(),
        },
        ReleaseId::new(input.release).map_err(|_| r218("presale.release"))?,
        input.published,
        pdf_sha256,
        input.fetched,
        input.terms_sha256,
        Principal::Human {
            person: PersonId::new(input.operator_person).map_err(|_| r218("presale.person"))?,
            role: RoleId::new("fforest-mirror").expect("valid mirror role"),
        },
    )
    .map_err(|_| r218("presale.snapshot"))?;
    let snapshot_id = snapshot.id();
    let snapshot_p8 = snapshot.p8_bytes();

    // Only a failed conversion can count as an unreadable document. A changed
    // binary or lost custody authority must stop staging altogether.
    let extracted = extractor.extract_layout(input.pdf_bytes);
    let text = match &extracted {
        Ok(bytes) => Ok(bytes.as_slice()),
        Err(e) if matches!(e.code(), REF_261 | REF_553) => Err(e.where_().as_str()),
        Err(e) => return Err(e.clone()),
    };
    let manifest = build_presale_manifest(
        input.source_id,
        input.package,
        input.sale_date,
        snapshot_id,
        text,
        headers,
        overrides,
    )?;
    let manifest_p8 =
        canonical::to_bytes(&manifest).map_err(|_| r218("presale.manifest_p8"))?;
    Ok(StagedPresaleResult {
        snapshot,
        snapshot_id,
        snapshot_p8,
        pdf_sha256,
        manifest,
        manifest_p8,
    })
}

// ----------------------------------------------------------------------------- Auctions & Drivers

/// Captured release entry fed into [`admit_auctions_and_drivers`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapturedDriverRelease {
    pub source_id: String,
    pub release: String,
    pub url: String,
    pub retrieved: RecordTime,
    pub http_status: u16,
    pub headers_sha256: Sha256,
    pub terms_sha256: Sha256,
    pub raw_bytes: Option<Vec<u8>>,
    /// Must be `true` before BCTS bulk CSV export may exit `Pending/268`.
    pub publisher_verified: bool,
    /// When `true` for BLS `WPU0811`, leaves it `Pending/268` with zero substitution.
    pub series_discontinued: bool,
    pub terms_verified: bool,
    pub licence_if_verified: LicenceTier,
    pub method_edition_stated: bool,
}

/// Admitted auction/driver record keeping custody separation and comparison-only flags.
#[derive(Clone, Debug, PartialEq)]
pub struct AdmittedDriverRelease {
    pub record: DataSourceRecord,
    pub receipt: MirrorReceipt,
    /// `true` strictly for `fred.houst` comparison-only cross-checks (`INV-P4`).
    pub comparison_only: bool,
    /// `true` when raw bytes live only under `custody/` (`B3D-WP-03-31`).
    pub in_custody: bool,
    pub storage_path: String,
}

/// Held pending auction/driver release (`FFOREST-REF-268`, exit 5).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PendingDriverRelease {
    pub source_id: String,
    pub release: String,
    pub code: u16,
    pub exit: u8,
    pub retryable: bool,
    pub reason: String,
    pub held_dependents: Vec<String>,
}

/// Outcome of [`admit_auctions_and_drivers`].
#[derive(Clone, Debug, PartialEq)]
pub struct DriverAdmissionReport {
    pub admitted: Vec<AdmittedDriverRelease>,
    pub pending: Vec<PendingDriverRelease>,
    /// True iff all four `B3D-WP-03-42` drivers (`frs_echo`, `63c`, `cbp`, `woody.cogen`) appear.
    pub declared_drivers_42_complete: bool,
    pub missing_declared_drivers: Vec<String>,
    pub custody_store: BTreeMap<String, Vec<u8>>,
    pub mirror_store: BTreeMap<String, Vec<u8>>,
}

/// Check that the manifest contains all four required `B3D-WP-03-42` mill-framing drivers.
pub fn check_declared_drivers_42(manifest: &[ManifestRow]) -> Vec<String> {
    let present: BTreeSet<&str> = manifest.iter().map(|r| r.source_id.as_str()).collect();
    REQUIRED_DECLARED_DRIVERS_42
        .iter()
        .filter(|k| !present.contains(**k))
        .map(|k| (*k).to_owned())
        .collect()
}

/// Reject selecting a comparison-only series (e.g. `fred.houst`) as a forecast resolver (`INV-P4`).
pub fn select_forecast_resolver<'a>(
    admitted: &'a [AdmittedDriverRelease],
    source_id: &str,
) -> Result<&'a AdmittedDriverRelease, Refusal> {
    let Some(entry) = admitted.iter().find(|a| a.record.source_id == source_id) else {
        return Err(Refusal::at(REF_268, "sources.auctions_drivers.resolver_missing").expect("268"));
    };
    if entry.comparison_only {
        return Err(r218("sources.auctions_drivers.comparison_only_resolver"));
    }
    Ok(entry)
}

/// Extract the lowercase host portion from an `https://` URL.
pub fn url_host(url: &str) -> Option<&str> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let host_port = rest.split('/').next()?;
    let host = host_port.split(':').next()?;
    if host.is_empty() { None } else { Some(host) }
}

/// Admit `BD-104` releases strictly from `reviewed_selection` (`docs/delivery/m0_week1_selection.md`)
/// in deterministic `(source_id, release)` order.
///
/// Every listed row ends in **exactly one** of `admitted` or `pending` (`268/5`).
pub fn admit_auctions_and_drivers(
    manifest: &[ManifestRow],
    reviewed_selection: &BTreeSet<(String, String)>,
    captures: &[CapturedDriverRelease],
) -> DriverAdmissionReport {
    let missing_declared_drivers = check_declared_drivers_42(manifest);
    let mut cap_map: BTreeMap<(&str, &str), &CapturedDriverRelease> = BTreeMap::new();
    for c in captures {
        cap_map.insert((c.source_id.as_str(), c.release.as_str()), c);
    }

    let mut rows: Vec<&ManifestRow> = manifest
        .iter()
        .filter(|r| reviewed_selection.contains(&(r.source_id.clone(), r.release.clone())))
        .collect();
    rows.sort_by(|a, b| {
        a.source_id
            .cmp(&b.source_id)
            .then_with(|| a.release.cmp(&b.release))
    });

    let mut admitted = Vec::new();
    let mut pending = Vec::new();
    let mut custody_store = BTreeMap::new();
    let mut mirror_store = BTreeMap::new();

    for row in rows {
        let held = vec![
            "BD-116".to_owned(),
            "BD-289".to_owned(),
            "BD-291".to_owned(),
            "GATE-FCST-01".to_owned(),
        ];
        let Some(cap) = cap_map.get(&(row.source_id.as_str(), row.release.as_str())) else {
            pending.push(PendingDriverRelease {
                source_id: row.source_id.clone(),
                release: row.release.clone(),
                code: REF_268.0,
                exit: 5,
                retryable: true,
                reason: "missing_capture".to_owned(),
                held_dependents: held,
            });
            continue;
        };
        if row.source_id == BCTS_BULK_CSV_KEY && !cap.publisher_verified {
            pending.push(PendingDriverRelease {
                source_id: row.source_id.clone(),
                release: row.release.clone(),
                code: REF_268.0,
                exit: 5,
                retryable: true,
                reason: "bcts_bulk_csv_unverified".to_owned(),
                held_dependents: held,
            });
            continue;
        }
        if row.source_id == BLS_WPU0811_KEY && cap.series_discontinued {
            pending.push(PendingDriverRelease {
                source_id: row.source_id.clone(),
                release: row.release.clone(),
                code: REF_268.0,
                exit: 5,
                retryable: true,
                reason: "bls_series_discontinued".to_owned(),
                held_dependents: held,
            });
            continue;
        }
        let Some(bytes) = &cap.raw_bytes else {
            pending.push(PendingDriverRelease {
                source_id: row.source_id.clone(),
                release: row.release.clone(),
                code: REF_268.0,
                exit: 5,
                retryable: true,
                reason: format!("http_status_{}", cap.http_status),
                held_dependents: held,
            });
            continue;
        };
        if cap.http_status != 200 {
            pending.push(PendingDriverRelease {
                source_id: row.source_id.clone(),
                release: row.release.clone(),
                code: REF_268.0,
                exit: 5,
                retryable: true,
                reason: format!("http_status_{}", cap.http_status),
                held_dependents: held,
            });
            continue;
        }

        // App. E.1 rule 3: unverified terms, WA DNR, and PRISM stay T3 until verified.
        let force_t3 =
            !cap.terms_verified || row.source_id == WA_DNR_KEY || row.source_id == PRISM_KEY;
        let licence = if force_t3 {
            LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 0,
            }
        } else {
            cap.licence_if_verified.clone()
        };
        let in_custody = matches!(licence, LicenceTier::T3IsolatedOrFactsOnly { .. });
        let body_sha = sha256(bytes);
        let hex = hex32(body_sha.0);
        let storage_path = if in_custody {
            let p = format!("custody/week1/raw/{hex}");
            custody_store.insert(p.clone(), bytes.clone());
            p
        } else {
            let p = format!("mirror/week1/raw/{hex}");
            mirror_store.insert(p.clone(), bytes.clone());
            p
        };

        let method = if row.source_id == BT23_KEY {
            EvidenceMethod::ModelBasedEstimate
        } else {
            EvidenceMethod::DirectMeasurement
        };
        let product = ProductRecord {
            product_id: format!("{}.primary", row.source_id),
            fields: vec!["value".to_owned()],
            method,
            error_model: None,
            lineage: BTreeSet::from([row.source_id.clone()]),
            native: None,
        };
        let versioned_id = format!("{}.{}", row.source_id, row.release);
        let mvc_tier = if row.source_id == BC_CAM_KEY {
            MvcTier::Mvc1DualRegion
        } else {
            MvcTier::Mvc0Wedge
        };
        let record = DataSourceRecord {
            source_id: versioned_id.clone(),
            canonical_url: row.url.clone(),
            retrieved: cap.retrieved,
            content_sha256: body_sha,
            terms_url: row.url.clone(),
            terms_sha256: cap.terms_sha256,
            vintage_tag: row.release.clone(),
            products: vec![product],
            coverage_mask_ref: None,
            licence,
            confidentiality: Label::public(),
            mvc_tier,
            dialect_id: format!("{}.v1", row.source_id),
        };
        let receipt = MirrorReceipt {
            source_id: versioned_id,
            tool: "curl".to_owned(),
            argv: vec!["--fail".to_owned()],
            http_status: cap.http_status,
            headers_sha256: cap.headers_sha256,
            body_bytes: bytes.len() as u64,
            content_sha256: body_sha,
            terms_sha256: cap.terms_sha256,
            members: Vec::new(),
            retrieved: cap.retrieved,
        };
        admitted.push(AdmittedDriverRelease {
            record,
            receipt,
            comparison_only: row.source_id == FRED_HOUST_KEY,
            in_custody,
            storage_path,
        });
    }

    DriverAdmissionReport {
        admitted,
        pending,
        declared_drivers_42_complete: missing_declared_drivers.is_empty(),
        missing_declared_drivers,
        custody_store,
        mirror_store,
    }
}

/// One parsed WA DNR or BCTS auction lot preserving `"no bid"` outcomes, native units, and
/// distinct appraised vs auctioned/issued volumes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuctionLotRecord {
    pub lot_id: String,
    pub outcome: String,
    pub bid_price_text: Option<String>,
    pub price_unit_id: u32,
    pub appraised_volume_product: String,
    pub appraised_volume_text: String,
    pub auctioned_volume_product: String,
    pub auctioned_volume_text: String,
}

/// Parse CSV/pipe auction results in quarantine (`lot_id,outcome,bid_price,appraised_vol,auctioned_vol`).
/// Refuses `330` outside mirror role on custody sources, `260` when publisher method edition is
/// unstated, and `261` on malformed rows (`dropped == 0` guaranteed on `Ok`).
pub fn parse_auction_lots_in_quarantine(
    source_key: &str,
    csv_text: &str,
    price_unit_id: u32,
    method_edition: Option<&str>,
    is_custody: bool,
    is_mirror_role: bool,
) -> Result<(Vec<AuctionLotRecord>, u64), Refusal> {
    if is_custody && !is_mirror_role {
        mirror_role_check_uids(None, 0)?;
    }
    if method_edition.is_none_or(|m| m.trim().is_empty()) {
        return Err(
            Refusal::at(REF_260, "sources.auctions_drivers.unstated_method_edition")
                .expect("ref 260"),
        );
    }
    let mut lines = csv_text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    let Some(header) = lines.next() else {
        return Err(Refusal::at(REF_261, "sources.auctions_drivers.empty_csv").expect("261"));
    };
    if header.split(',').count() != 5 {
        return Err(Refusal::at(REF_261, "sources.auctions_drivers.bad_header").expect("261"));
    }
    let mut lots = Vec::new();
    for line in lines {
        let cols: Vec<&str> = line.split(',').map(str::trim).collect();
        if cols.len() != 5 || cols[0].is_empty() || cols[1].is_empty() {
            return Err(Refusal::at(REF_261, "sources.auctions_drivers.bad_lot_row").expect("261"));
        }
        let bid_price_text = if cols[2].is_empty() || cols[1].eq_ignore_ascii_case("no bid") {
            None
        } else {
            Some(cols[2].to_owned())
        };
        lots.push(AuctionLotRecord {
            lot_id: cols[0].to_owned(),
            outcome: cols[1].to_owned(),
            bid_price_text,
            price_unit_id,
            appraised_volume_product: format!("{source_key}.vol_appraised"),
            appraised_volume_text: cols[3].to_owned(),
            auctioned_volume_product: format!("{source_key}.vol_auctioned"),
            auctioned_volume_text: cols[4].to_owned(),
        });
    }
    Ok((lots, 0))
}

fn hex32(bytes: [u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::data_contract::{
        ExportBundle, ExportKind, ExportMember, ProductPolicy, ValidationCorpusManifest, admit,
        verify_export,
    };
    use fforest_core::ids::Digest32;
    use fforest_core::refusal::{REF_253, REF_330};
    use fforest_core::time::{CivilDate, TimeEvidence, TimeSource};
    use fforest_core::units::{MeasUnit, QuantityKind, UnitRegistry};
    use std::path::PathBuf;

    const BASE_UNITS_TOML: &str = include_str!("../../../../../registries/units.toml");
    const REPO_PRESALE_TOML: &[u8] =
        include_bytes!("../../../../../registries/presale_headers.toml");
    const FX_PRESALE_HEADERS: &[u8] =
        include_bytes!("../../tests/fixtures/presale/presale_headers.fixture.toml");
    const FX_PRESALE_GOLDEN: &[u8] =
        include_bytes!("../../tests/fixtures/presale/bcts_species_manifest.golden.json");

    struct StubPdf {
        pin: OraclePin,
        result: Result<Vec<u8>, Refusal>,
    }

    impl PdfTextExtractor for StubPdf {
        fn tool_name(&self) -> &str {
            &self.pin.tool
        }
        fn tool_version(&self) -> &str {
            &self.pin.expected_version
        }
        fn tool_sha256(&self) -> Sha256 {
            self.pin.expected_sha256
        }
        fn extract_layout(&self, _pdf_bytes: &[u8]) -> Result<Vec<u8>, Refusal> {
            self.result.clone()
        }
    }

    fn pdf_pin() -> OraclePin {
        OraclePin {
            tool: "pdftotext".into(),
            path: PathBuf::from("/usr/bin/pdftotext"),
            expected_version: "24.08.0".into(),
            expected_sha256: sha256(b"pdftotext-24.08.0"),
        }
    }

    fn ft(y: i32, m: u8, d: u8) -> ForestTime {
        ForestTime::from_civil(CivilDate::new(y, m, d).unwrap(), 0).unwrap()
    }

    fn rt() -> RecordTime {
        let t = ft(2026, 2, 10);
        RecordTime::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .unwrap()
    }

    fn mrow(sid: &str, url: &str, rel: &str) -> ManifestRow {
        ManifestRow {
            source_id: sid.into(),
            url: url.into(),
            release: rel.into(),
            terms_sha256: sha256(b"terms"),
            terms_url: None,
            protected: sid == WA_DNR_KEY || sid == PRISM_KEY,
        }
    }

    fn cap_ok(sid: &str, url: &str, rel: &str, body: &[u8], lic: LicenceTier) -> CapturedDriverRelease {
        CapturedDriverRelease {
            source_id: sid.into(),
            release: rel.into(),
            url: url.into(),
            retrieved: rt(),
            http_status: 200,
            headers_sha256: sha256(b"hdr"),
            terms_sha256: sha256(b"terms"),
            raw_bytes: Some(body.to_vec()),
            publisher_verified: true,
            series_discontinued: false,
            terms_verified: true,
            licence_if_verified: lic,
            method_edition_stated: true,
        }
    }

    fn sel(rows: &[ManifestRow]) -> BTreeSet<(String, String)> {
        rows.iter()
            .map(|r| (r.source_id.clone(), r.release.clone()))
            .collect()
    }

    #[test]
    fn census_vs_fred_separate() {
        let rows = vec![
            mrow(CENSUS_NRC_KEY, "https://www.census.gov/construction/nrc/", "2026-01"),
            mrow(FRED_HOUST_KEY, "https://fred.stlouisfed.org/series/HOUST", "2026-01"),
        ];
        let caps = vec![
            cap_ok(CENSUS_NRC_KEY, &rows[0].url, "2026-01", b"nrc", LicenceTier::T1PublicDomain),
            cap_ok(FRED_HOUST_KEY, &rows[1].url, "2026-01", b"fred", LicenceTier::T1PublicDomain),
        ];
        let rep = admit_auctions_and_drivers(&rows, &sel(&rows), &caps);
        assert_eq!(rep.admitted.len(), 2);
        assert_ne!(rep.admitted[0].record.source_id, rep.admitted[1].record.source_id);
        assert!(select_forecast_resolver(&rep.admitted, "census.nrc.2026-01").is_ok());
        assert_eq!(
            select_forecast_resolver(&rep.admitted, "fred.houst.2026-01")
                .unwrap_err()
                .code(),
            REF_218
        );
    }

    #[test]
    fn bps_pinned_at_publisher() {
        let rows = vec![mrow(CENSUS_BPS_KEY, "https://www.census.gov/construction/bps/", "2026-01")];
        let caps = vec![cap_ok(CENSUS_BPS_KEY, &rows[0].url, "2026-01", b"bps", LicenceTier::T1PublicDomain)];
        let rep = admit_auctions_and_drivers(&rows, &sel(&rows), &caps);
        let host = url_host(&rep.admitted[0].record.canonical_url).unwrap();
        assert!(host == "census.gov" || host.ends_with(".census.gov"));
    }

    #[test]
    fn iam_cam_separate() {
        let rows = vec![
            mrow(BC_IAM_KEY, "https://www2.gov.bc.ca/iam.pdf", "2026"),
            mrow(BC_CAM_KEY, "https://www2.gov.bc.ca/cam.pdf", "2026"),
        ];
        let ogl = LicenceTier::T2OpenAttribution {
            licence_id: "OGL-BC".into(),
            required_notice: "OGL-BC notice".into(),
            change_note_required: false,
        };
        let caps = vec![
            cap_ok(BC_IAM_KEY, &rows[0].url, "2026", b"iam-bytes", ogl.clone()),
            cap_ok(BC_CAM_KEY, &rows[1].url, "2026", b"cam-bytes", ogl),
        ];
        let rep = admit_auctions_and_drivers(&rows, &sel(&rows), &caps);
        assert_eq!(rep.admitted.len(), 2);
        assert_ne!(rep.admitted[0].record.source_id, rep.admitted[1].record.source_id);
        assert_ne!(
            rep.admitted[0].record.content_sha256,
            rep.admitted[1].record.content_sha256
        );
    }

    #[test]
    fn bcts_bulk_csv_pending() {
        let rows = vec![mrow(BCTS_BULK_CSV_KEY, "https://www2.gov.bc.ca/bcts.csv", "2026-01")];
        let mut cap = cap_ok(BCTS_BULK_CSV_KEY, &rows[0].url, "2026-01", b"a,b\n1,2\n", LicenceTier::T1PublicDomain);
        cap.publisher_verified = false;
        let rep = admit_auctions_and_drivers(&rows, &sel(&rows), &[cap]);
        assert!(rep.admitted.is_empty());
        assert_eq!(rep.pending.len(), 1);
        assert_eq!(rep.pending[0].code, 268);
        assert_eq!(rep.pending[0].exit, 5);
    }

    #[test]
    fn wa_no_bid_kept() {
        let csv = "lot_id,outcome,bid_price,appraised_vol,auctioned_vol\nL-100,awarded,412.50,1200,1150\nL-101,no bid,,800,800\n";
        let (lots, dropped) = parse_auction_lots_in_quarantine(
            WA_DNR_KEY,
            csv,
            UNIT_USD_PER_MBF,
            Some("wadnr.auction.2026"),
            true,
            true,
        )
        .unwrap();
        assert_eq!(dropped, 0);
        assert_eq!(lots.len(), 2);
        assert_eq!(lots[1].outcome, "no bid");
        assert!(lots[1].bid_price_text.is_none());
    }

    #[test]
    fn native_auction_units() {
        let wa_csv = "lot_id,outcome,bid_price,appraised_vol,auctioned_vol\nW1,awarded,385.00,500,500\n";
        let (wa, _) = parse_auction_lots_in_quarantine(WA_DNR_KEY, wa_csv, UNIT_USD_PER_MBF, Some("m"), true, true).unwrap();
        assert_eq!(wa[0].price_unit_id, UNIT_USD_PER_MBF);
        assert_eq!(wa[0].bid_price_text.as_deref(), Some("385.00"));

        let bc_csv = "lot_id,outcome,bid_price,appraised_vol,auctioned_vol\nB1,awarded,64.25,10000,9800\n";
        let (bc, _) = parse_auction_lots_in_quarantine(BCTS_KEY, bc_csv, UNIT_CAD_PER_M3, Some("m"), false, false).unwrap();
        assert_eq!(bc[0].price_unit_id, UNIT_CAD_PER_M3);
        assert_eq!(bc[0].bid_price_text.as_deref(), Some("64.25"));
    }

    #[test]
    fn volumes_distinct() {
        let csv = "lot_id,outcome,bid_price,appraised_vol,auctioned_vol\nW1,awarded,400,1200,1050\n";
        let (lots, _) = parse_auction_lots_in_quarantine(WA_DNR_KEY, csv, UNIT_USD_PER_MBF, Some("m"), true, true).unwrap();
        assert_ne!(lots[0].appraised_volume_product, lots[0].auctioned_volume_product);
        assert_eq!(lots[0].appraised_volume_text, "1200");
        assert_eq!(lots[0].auctioned_volume_text, "1050");
    }

    #[test]
    fn ogl_bc_notice_253() {
        let ogl = LicenceTier::T2OpenAttribution {
            licence_id: "OGL-BC".into(),
            required_notice: "Open Government Licence - British Columbia".into(),
            change_note_required: false,
        };
        let rows = vec![mrow(BC_IAM_KEY, "https://www2.gov.bc.ca/iam.pdf", "2026")];
        let caps = vec![cap_ok(BC_IAM_KEY, &rows[0].url, "2026", b"iam", ogl)];
        let rep = admit_auctions_and_drivers(&rows, &sel(&rows), &caps);
        let rec = rep.admitted[0].record.clone();
        let day = CivilDate::new(2026, 2, 10).unwrap();
        let lic = admit(&rec, &ProductPolicy::PublicCore, &[], day).unwrap();
        let manifest = ValidationCorpusManifest {
            corpus_id: "mvc0-2026-02-10".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: true,
            sources: vec![rec],
            licences: lic,
            notice_bundle_sha256: None,
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        let bundle = ExportBundle {
            policy: ProductPolicy::PublicCore,
            as_of: ft(2026, 2, 10),
            members: vec![ExportMember {
                name: "iam_facts.json".into(),
                kind: ExportKind::Facts,
                source_ids: Vec::new(),
                bytes: b"{}".to_vec(),
            }],
            raw_source_digests: BTreeMap::new(),
        };
        let err = verify_export(&manifest, &bundle, None, None, &[]).unwrap_err();
        assert_eq!(err.code(), REF_253);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn prism_is_t3() {
        let rows = vec![mrow(PRISM_KEY, "https://prism.oregonstate.edu", "2026-01")];
        let caps = vec![cap_ok(PRISM_KEY, &rows[0].url, "2026-01", b"grid", LicenceTier::T1PublicDomain)];
        let rep = admit_auctions_and_drivers(&rows, &sel(&rows), &caps);
        assert!(matches!(
            rep.admitted[0].record.licence,
            LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                ..
            }
        ));
        assert!(rep.admitted[0].in_custody);
    }

    #[test]
    fn wpu0811_discontinued_pending() {
        let rows = vec![mrow(BLS_WPU0811_KEY, "https://data.bls.gov/timeseries/WPU0811", "2026-01")];
        let mut cap = cap_ok(BLS_WPU0811_KEY, &rows[0].url, "2026-01", b"discontinued", LicenceTier::T1PublicDomain);
        cap.series_discontinued = true;
        let rep = admit_auctions_and_drivers(&rows, &sel(&rows), &[cap]);
        assert!(rep.admitted.is_empty());
        assert_eq!(rep.pending[0].source_id, BLS_WPU0811_KEY);
        assert_eq!(rep.pending[0].code, 268);
        assert!(!rep.admitted.iter().any(|a| a.record.source_id.contains("wpu085")));
    }

    #[test]
    fn bt23_model_based() {
        let rows = vec![mrow(BT23_KEY, "https://bioenergykdf.ornl.gov/bt23-forestry-download", "BT23")];
        let caps = vec![cap_ok(BT23_KEY, &rows[0].url, "BT23", b"bt23", LicenceTier::T1PublicDomain)];
        let rep = admit_auctions_and_drivers(&rows, &sel(&rows), &caps);
        assert_eq!(rep.admitted[0].record.products[0].method, EvidenceMethod::ModelBasedEstimate);
    }

    #[test]
    fn declared_drivers_42() {
        let full = vec![
            mrow("epa.frs_echo", "https://www.epa.gov/frs", "2026"),
            mrow("eia.63c", "https://www.eia.gov/biofuels/biomass/", "2026"),
            mrow("census.cbp", "https://www.census.gov/cbp", "2024"),
            mrow("woody.cogen", "https://example.invalid/cogen", "2026"),
        ];
        assert!(check_declared_drivers_42(&full).is_empty());
        let missing_one = &full[..3];
        let rep = admit_auctions_and_drivers(missing_one, &sel(missing_one), &[]);
        assert!(!rep.declared_drivers_42_complete);
        assert_eq!(rep.missing_declared_drivers, vec!["woody.cogen"]);
    }

    #[test]
    fn unnamed_row_not_captured() {
        let rows = vec![mrow(CENSUS_NRC_KEY, "https://www.census.gov/construction/nrc/", "2026-01")];
        let caps = vec![cap_ok(CENSUS_NRC_KEY, &rows[0].url, "2026-01", b"nrc", LicenceTier::T1PublicDomain)];
        let empty_sel = BTreeSet::new();
        let rep = admit_auctions_and_drivers(&rows, &empty_sel, &caps);
        assert!(rep.admitted.is_empty());
        assert!(rep.pending.is_empty());
        assert!(rep.mirror_store.is_empty());
    }

    #[test]
    fn source_rows_added() {
        let rows = canonical_auction_driver_source_rows().expect("S0 decode_sources_toml");
        assert!(rows.len() >= 16);
        for r in &rows {
            let sid = format!("{}.2026", r.key);
            assert!(sid.starts_with(&r.key));
        }
    }

    #[test]
    fn unit_rows_added() {
        let combined = format!("{BASE_UNITS_TOML}\n{AUCTION_UNITS_TOML}");
        let reg = UnitRegistry::parse(combined.as_bytes()).expect("parse auction units");
        assert_eq!(
            reg.units().find(|u| u.id == MeasUnit(UNIT_USD_PER_MBF)).unwrap().dimension,
            QuantityKind::Price
        );
        assert_eq!(
            reg.units().find(|u| u.id == MeasUnit(UNIT_CAD_PER_M3)).unwrap().dimension,
            QuantityKind::Price
        );
        let dup = format!("{combined}\n[[unit]]\nid = 34\ndimension = \"Price\"\nbases = []\n");
        assert!(UnitRegistry::parse(dup.as_bytes()).is_err());
    }

    #[test]
    fn unstated_method_no_row() {
        let err = parse_auction_lots_in_quarantine(
            BCTS_KEY,
            "lot_id,outcome,bid_price,appraised_vol,auctioned_vol\nB1,awarded,50,100,100\n",
            UNIT_CAD_PER_M3,
            None,
            false,
            true,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_260);
    }

    #[test]
    fn custody_only() {
        let rows = vec![
            mrow(WA_DNR_KEY, "https://dnr.wa.gov/results", "2026-01"),
            mrow(PRISM_KEY, "https://prism.oregonstate.edu", "2026-01"),
        ];
        let caps = vec![
            cap_ok(WA_DNR_KEY, &rows[0].url, "2026-01", b"wa", LicenceTier::T1PublicDomain),
            cap_ok(PRISM_KEY, &rows[1].url, "2026-01", b"prism", LicenceTier::T1PublicDomain),
        ];
        let rep = admit_auctions_and_drivers(&rows, &sel(&rows), &caps);
        assert!(rep.mirror_store.is_empty());
        assert_eq!(rep.custody_store.len(), 2);
        assert!(rep.custody_store.keys().all(|k| k.starts_with("custody/")));

        let err = parse_auction_lots_in_quarantine(WA_DNR_KEY, "a,b,c,d,e\n", UNIT_USD_PER_MBF, Some("m"), true, false)
            .unwrap_err();
        assert_eq!(err.code(), REF_330);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn presale_snapshot() {
        let reg = parse_presale_headers_toml("fx.toml", FX_PRESALE_HEADERS).unwrap();
        let pin = pdf_pin();
        let pdf_ext = StubPdf {
            pin: pin.clone(),
            result: Ok(b"Net Merchantable Volume by Species\nSpruce 1200\n".to_vec()),
        };
        let input = PresalePackageInput {
            source_id: BCTS_KEY,
            package: "TA0123.pdf",
            sale_date: "2026-02-15",
            release: "2026-02",
            published: rt(),
            fetched: ft(2026, 2, 10),
            terms_sha256: sha256(b"ogl-bc"),
            operator_person: "mirror-op",
            pdf_bytes: b"%PDF-bcts-ta0123",
            is_mirror_role: true,
        };
        let staged = stage_and_classify_presale(&input, &pdf_ext, &pin, &reg, &OpenFcst3Overrides::default()).unwrap();
        assert_eq!(staged.snapshot_id, staged.snapshot.id());
        assert!(staged.snapshot.witness().is_none());

        // Agent caller refuses 330 with zero bytes staged.
        let mut agent_in = input;
        agent_in.is_mirror_role = false;
        let err = stage_and_classify_presale(&agent_in, &pdf_ext, &pin, &reg, &OpenFcst3Overrides::default())
            .unwrap_err();
        assert_eq!(err.code(), REF_330);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn presale_extraction_errors_preserve_authority() {
        let blocked = |tool: &str, result| {
            let mut pin = pdf_pin();
            pin.tool = tool.into();
            let ext = StubPdf { pin: pin.clone(), result };
            presale_case(&ext, &pin, BCTS_KEY, b"%PDF-package")
                .err().map(|e| e.code())
        };
        let pin_error = fforest_core::refusal::REF_526;
        let wrong = blocked("other", Ok(b"Net Merchantable Volume by Species".to_vec()));
        let changed = blocked("pdftotext", Err(Refusal::at(pin_error, "test.changed").unwrap()));
        let role = blocked("pdftotext", mirror_role_check_uids(None, 0).map(|()| vec![]));
        assert_eq!([wrong, changed, role], [Some(pin_error), Some(pin_error), Some(REF_330)]);
    }

    fn presale_case(
        ext: &dyn PdfTextExtractor, pin: &OraclePin, source: &str, pdf: &[u8],
    ) -> Result<StagedPresaleResult, Refusal> {
        let reg = parse_presale_headers_toml("fx.toml", FX_PRESALE_HEADERS).unwrap();
        let input = PresalePackageInput {
            source_id: source,
            package: "TA0999.pdf",
            sale_date: "2026-02-20",
            release: "2026-02",
            published: rt(),
            fetched: ft(2026, 2, 10),
            terms_sha256: sha256(b"ogl-bc"),
            operator_person: "mirror-op",
            pdf_bytes: pdf,
            is_mirror_role: true,
        };
        stage_and_classify_presale(&input, ext, pin, &reg, &OpenFcst3Overrides::default())
    }

    #[test]
    #[cfg(unix)]
    #[ignore = "requires an explicit Poppler fixture pin"]
    fn installed_converter_to_presale_manifests() {
        use crate::mirror::pdf::tests::{document, installed};

        let (ext, pin) = installed();
        for (source, header) in [
            (BCTS_KEY, "Net Merchantable Volume by Species"),
            (WA_DNR_KEY, "Timber Cruise Volume by Species"),
        ] {
            let pdf = document(header);
            let staged = presale_case(&ext, &pin, source, &pdf).unwrap();
            assert_eq!(staged.snapshot.sha256(), sha256(&pdf));
            assert_eq!(staged.manifest.text_sha256, Some(sha256(format!("{header}\n\x0c").as_bytes())));
            assert!(staged.manifest.qualifying);
            assert_eq!(staged.manifest.breakdowns, ["species"]);
            let failed = presale_case(&ext, &pin, source, b"%PDF-truncated").unwrap();
            assert!(!failed.manifest.qualifying);
            assert!(failed.manifest.text_sha256.is_none());
            assert_eq!(failed.manifest.reason.as_deref(), Some("mirror.pdftotext.exit"));
        }
    }

    #[test]
    fn presale_classified() {
        let pin = pdf_pin();
        let mk = |res: Result<Vec<u8>, &'static str>| {
            let ext = StubPdf {
                pin: pin.clone(),
                result: res.map_err(|loc| Refusal::at(REF_261, loc).unwrap()),
            };
            presale_case(&ext, &pin, BCTS_KEY, b"%PDF-pkg").unwrap()
        };
        let q = mk(Ok(b"Net Merchantable Volume by Species\n".to_vec()));
        assert!(q.manifest.qualifying && !q.manifest.review);
        assert_eq!(q.pdf_sha256, sha256(b"%PDF-pkg"));
        assert_eq!(q.manifest.text_sha256, Some(sha256(b"Net Merchantable Volume by Species\n")));

        let none = mk(Ok(b"Cover letter with total volume only\n".to_vec()));
        assert!(!none.manifest.qualifying && !none.manifest.review && none.manifest.reason.is_none());

        let unp = mk(Err("pdftotext.corrupt_xref"));
        assert!(!unp.manifest.qualifying && unp.manifest.text_sha256.is_none() && unp.manifest.reason.is_some());

        let amb = mk(Ok(b"Estimated Timber Breakdown Summary\n".to_vec()));
        assert!(!amb.manifest.qualifying && amb.manifest.review);
    }

    #[test]
    fn presale_manifest_golden() {
        // Committed empty registry parses cleanly under §30.6 subset.
        let committed = parse_presale_headers_toml("registries/presale_headers.toml", REPO_PRESALE_TOML)
            .expect("committed presale_headers.toml parses");
        assert!(committed.rows.is_empty());

        let reg = parse_presale_headers_toml("presale_headers.fixture.toml", FX_PRESALE_HEADERS).unwrap();
        let snap_id = SnapshotId(Digest32([0x42; 32]));
        let text = b"Timber Cruise Summary\nNet Merchantable Volume by Species\nVolume by Grade Table\n";
        let m = build_presale_manifest(
            BCTS_KEY,
            "TA0123.pdf",
            "2026-02-15",
            snap_id,
            Ok(text),
            &reg,
            &OpenFcst3Overrides::default(),
        )
        .unwrap();
        let got = canonical::to_bytes(&m).unwrap();
        let want = FX_PRESALE_GOLDEN
            .strip_suffix(b"\n")
            .unwrap_or(FX_PRESALE_GOLDEN);
        assert_eq!(got, want, "golden mismatch: got={}", String::from_utf8_lossy(&got));
        assert_eq!(m.breakdowns, vec!["grade", "species"]);
        assert_eq!(m.patterns_sha256, sha256(FX_PRESALE_HEADERS));

        // Duplicate (source_id, header) row refuses REF_218.
        let dup = format!(
            "{}\n[[header]]\nsource_id = \"bcgov.bcts\"\nbreakdown = \"species\"\nkind = \"qualifies\"\nheader = \"Net Merchantable Volume by Species\"\n",
            std::str::from_utf8(FX_PRESALE_HEADERS).unwrap()
        );
        assert_eq!(
            parse_presale_headers_toml("dup.toml", dup.as_bytes()).unwrap_err().code(),
            REF_218
        );
    }

    #[test]
    fn presale_qualifies() {
        let reg = parse_presale_headers_toml("fx.toml", FX_PRESALE_HEADERS).unwrap();
        let snap_id = SnapshotId(Digest32([0x11; 32]));
        // Matches only after NFKC (fullwidth 'Ｎ', NBSP '\u{00A0}'), case-fold, and space collapsing.
        let nfkc_line = "  \u{FF2E}ET\u{00A0}\u{00A0}MERCHANTABLE   volume\tby   SPECIES  \n";
        let m = build_presale_manifest(
            BCTS_KEY,
            "TA-NFKC.pdf",
            "2026-03-01",
            snap_id,
            Ok(nfkc_line.as_bytes()),
            &reg,
            &OpenFcst3Overrides::default(),
        )
        .unwrap();
        assert!(m.qualifying);
        assert_eq!(m.breakdowns, vec!["species"]);

        // Header registered under bcgov.bcts does NOT match wadnr.auction_results.
        let wrong_src = build_presale_manifest(
            WA_DNR_KEY,
            "WA-01.pdf",
            "2026-03-01",
            snap_id,
            Ok(nfkc_line.as_bytes()),
            &reg,
            &OpenFcst3Overrides::default(),
        )
        .unwrap();
        assert!(!wrong_src.qualifying);
    }

    #[test]
    fn presale_ambiguous_review() {
        let reg = parse_presale_headers_toml("fx.toml", FX_PRESALE_HEADERS).unwrap();
        let snap_id = SnapshotId(Digest32([0x22; 32]));
        let amb = b"Estimated Timber Breakdown Summary\n";
        let m = build_presale_manifest(
            BCTS_KEY,
            "TA-AMB.pdf",
            "2026-03-01",
            snap_id,
            Ok(amb),
            &reg,
            &OpenFcst3Overrides::default(),
        )
        .unwrap();
        assert!(m.review && !m.qualifying);

        let mut ov = OpenFcst3Overrides::default();
        ov.qualifying_packages.insert((BCTS_KEY.into(), "TA-AMB.pdf".into()));
        let m_ov = build_presale_manifest(BCTS_KEY, "TA-AMB.pdf", "2026-03-01", snap_id, Ok(amb), &reg, &ov).unwrap();
        assert!(m_ov.review && m_ov.qualifying);
    }

    #[test]
    fn presale_unparsable_reason() {
        let reg = parse_presale_headers_toml("fx.toml", FX_PRESALE_HEADERS).unwrap();
        let snap_id = SnapshotId(Digest32([0x33; 32]));
        let failed = build_presale_manifest(
            BCTS_KEY,
            "BAD.pdf",
            "2026-03-01",
            snap_id,
            Err("pdftotext_exit_1"),
            &reg,
            &OpenFcst3Overrides::default(),
        )
        .unwrap();
        assert!(failed.text_sha256.is_none() && !failed.qualifying && failed.reason.as_deref() == Some("pdftotext_exit_1"));

        let empty = build_presale_manifest(
            BCTS_KEY,
            "EMPTY.pdf",
            "2026-03-01",
            snap_id,
            Ok(b""),
            &reg,
            &OpenFcst3Overrides::default(),
        )
        .unwrap();
        assert_eq!(empty.text_sha256, Some(sha256(b"")));
        assert!(!empty.qualifying && empty.reason.as_deref() == Some("empty_extraction"));
    }

    #[test]
    fn presale_wa_dnr_from_bd115() {
        let raw_pdf = b"%PDF-wa-dnr-notice-of-sale-105432";
        let bd115_receipt = MirrorReceipt {
            source_id: WA_DNR_KEY.into(),
            tool: "curl".into(),
            argv: vec!["--fail".into()],
            http_status: 200,
            headers_sha256: sha256(b"hdr"),
            body_bytes: raw_pdf.len() as u64,
            content_sha256: sha256(raw_pdf),
            terms_sha256: sha256(b"wa-terms"),
            members: Vec::new(),
            retrieved: rt(),
        };
        let reg = parse_presale_headers_toml("fx.toml", FX_PRESALE_HEADERS).unwrap();
        let pin = pdf_pin();
        let ext = StubPdf {
            pin: pin.clone(),
            result: Ok(b"Timber Cruise Volume by Species (MBF)\nDouglas-fir 2400\n".to_vec()),
        };
        let inp = PresalePackageInput {
            source_id: WA_DNR_KEY,
            package: "WA-105432.pdf",
            sale_date: "2026-03-10",
            release: "2026-03",
            published: bd115_receipt.retrieved,
            fetched: ft(2026, 3, 1),
            terms_sha256: bd115_receipt.terms_sha256,
            operator_person: "mirror-op",
            pdf_bytes: raw_pdf,
            is_mirror_role: true,
        };
        let staged = stage_and_classify_presale(&inp, &ext, &pin, &reg, &OpenFcst3Overrides::default()).unwrap();
        assert_eq!(staged.snapshot.sha256(), bd115_receipt.content_sha256);
        assert!(staged.manifest.qualifying);
        assert_eq!(staged.manifest.breakdowns, vec!["species"]);
    }

    #[test]
    fn prop_admission_idempotent_order_independent_partition_and_comparison_isolation() {
        let rows = vec![
            mrow(CENSUS_NRC_KEY, "https://www.census.gov/construction/nrc/", "2026-01"),
            mrow(BLS_WPU0811_KEY, "https://data.bls.gov/timeseries/WPU0811", "2026-01"),
            mrow(FRED_HOUST_KEY, "https://fred.stlouisfed.org/series/HOUST", "2026-01"),
            mrow(BCTS_BULK_CSV_KEY, "https://www2.gov.bc.ca/bcts.csv", "2026-01"),
            mrow(BT23_KEY, "https://bioenergykdf.ornl.gov/bt23-forestry-download", "BT23"),
        ];
        let mut bulk_cap = cap_ok(BCTS_BULK_CSV_KEY, &rows[3].url, "2026-01", b"csv", LicenceTier::T1PublicDomain);
        bulk_cap.publisher_verified = false;
        let caps = vec![
            cap_ok(CENSUS_NRC_KEY, &rows[0].url, "2026-01", b"nrc", LicenceTier::T1PublicDomain),
            cap_ok(BLS_WPU0811_KEY, &rows[1].url, "2026-01", b"bls", LicenceTier::T1PublicDomain),
            cap_ok(FRED_HOUST_KEY, &rows[2].url, "2026-01", b"fred", LicenceTier::T1PublicDomain),
            bulk_cap,
        ];
        let s = sel(&rows);
        let base = admit_auctions_and_drivers(&rows, &s, &caps);
        // Every listed row ends in exactly one of admitted or pending.
        assert_eq!(base.admitted.len() + base.pending.len(), rows.len());
        // Idempotent & order independent.
        let mut rev_rows = rows.clone();
        rev_rows.reverse();
        let mut rev_caps = caps.clone();
        rev_caps.reverse();
        let got = admit_auctions_and_drivers(&rev_rows, &s, &rev_caps);
        assert_eq!(got, base);

        // Comparison isolation: removing FRED changes no non-FRED admitted record.
        let no_fred_rows: Vec<ManifestRow> = rows.into_iter().filter(|r| r.source_id != FRED_HOUST_KEY).collect();
        let no_fred = admit_auctions_and_drivers(&no_fred_rows, &sel(&no_fred_rows), &caps);
        let base_non_fred: Vec<&AdmittedDriverRelease> = base.admitted.iter().filter(|a| !a.comparison_only).collect();
        let got_non_fred: Vec<&AdmittedDriverRelease> = no_fred.admitted.iter().collect();
        assert_eq!(got_non_fred, base_non_fred);
    }
}
