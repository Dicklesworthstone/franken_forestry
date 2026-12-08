//! §33.8 M0 Week-1 spatial seed, covariate, terrain, ecological-unit, and road mirror admission:
//! TreeMap 2023 (`RDS-2026-0038`), LANDFIRE 2025 CONUS Final (`LF 2025 CONUS Final`), LCMS
//! (`v2025-11`), wedge SSURGO survey areas, plus 3DEP 30 m / 10 m DEM tiles, ECOMAP 2007
//! (`S_USA.EcomapSubsections`), TIGER/Line roads, and EDW roads (`BD-101`, ingest closure,
//! layer V, ADR-DATA-04, ADR-DATA-06, ADR-DATA-10, B3D-WP-03-01, -13, -19, -31, -32, -55, -86,
//! B3D-WP-04-41).
//!
//! Confinement invariants:
//! - Never spawns OS subprocesses (`check-caps`): coverage-mask WKT conversion runs through
//!   [`GdalMaskExtractor`] verified against its pinned `FF-ORA` [`OraclePin`] (`FFOREST-REF-526`).
//! - Never reads wall-clock or monotonic system timers.
//! - Protected/T3 raw bytes (including unverified terms per App. E.1 rules 3 & 4 and LANDFIRE
//!   restricted reference plots) stay strictly in `custody/` (`B3D-WP-03-31`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use fforest_core::authz::Label;
use fforest_core::data_contract::{
    CoverageMask, DataSourceRecord, EmittedCell, EvidenceMethod, LicenceTier, MirrorReceipt,
    MvcTier, ProductRecord, SourceRow, decode_sources_toml,
};
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{REF_218, REF_254, REF_256, Refusal};

use crate::compile::{admits_stand_prior, verify_mask_binding};
use crate::dialects::{DialectRegistry, DialectRow};
use crate::mirror::{IngestCasStore, ManifestRow, OraclePin};
use crate::quarantine::CellOutcome;
use crate::sources::fiadb::sql_value_to_cell;
use crate::sources::week1::{
    CapturedRelease, GdalMaskExtractor, MaskBuildRequest, MaskCasArtifact, PendingAdmission,
    SelectionLine, StoredObjectRef, build_mask_via_pinned_gdal, pending_268, resolve_licence_e1,
    store_coverage_mask, verify_and_store_capture,
};
use crate::sources::{TableReader, read_table};

/// Pinned exact release labels enforced by `BD-101`.
pub const PINNED_TREEMAP_RELEASE: &str = "RDS-2026-0038";
pub const PINNED_LANDFIRE_RELEASE: &str = "LF 2025 CONUS Final";
pub const PINNED_LCMS_RELEASE: &str = "v2025-11";
pub const PINNED_ECOMAP_RELEASE: &str = "ECOMAP07";

/// Canonical unversioned `registries/sources.toml` keys for the 4 original + 4 `B3D-WP-04-41`
/// families. SSURGO survey areas use prefix `nrcs.ssurgo.<survey_area>`.
pub const KEY_TREEMAP: &str = "fs.treemap";
pub const KEY_LANDFIRE: &str = "landfire.lf";
pub const KEY_LCMS: &str = "fs.lcms";
pub const KEY_SSURGO_PREFIX: &str = "nrcs.ssurgo.";
pub const KEY_3DEP: &str = "usgs.3dep";
pub const KEY_ECOMAP07: &str = "fs.ecomap07";
pub const KEY_TIGER_ROADS: &str = "census.tiger_roads";
pub const KEY_EDW_ROADS: &str = "fs.edw_roads";

/// Dependents held when a spatial seed/covariate release stays Pending (`268`).
pub const HELD_LANDBASE_CONSUMERS: &[&str] = &["BD-114", "BD-130", "MVC-0"];
/// Additional dependent held when the `GATE-INT-FSQL-02` GeoPackage stays Pending (`268`).
pub const HELD_GPKG_CONSUMERS: &[&str] = &["BD-113", "BD-114", "BD-130", "MVC-0"];

/// Candidate `FMT-DATASRC-1` `[[source]]` rows (`registries/sources.toml` schema, `B3D-WP-03-01`)
/// for the four original `BD-101` sources plus the four `B3D-WP-04-41` sources. Committed
/// `registries/sources.toml` remains untouched pending reviewed `m0_week1_selection.md` entries.
pub const RASTERS_SOILS_SOURCES_TOML: &str = r#"
[[source]]
key = "fs.treemap"
publisher = "USDA Forest Service"
canonical_url = "https://doi.org/10.2737/RDS-2026-0038"
terms_url = "https://doi.org/10.2737/RDS-2026-0038"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["Aggregate use only (255); inherits FIA fuzzing (E255); check EE 2026-1 (OPEN-DATA-4)"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "treemap_2023_imputed_plots"
fields = ["TM_ID", "FORTYPCD", "BALIVE", "TPA_LIVE"]
method = "Imputation"

[[source]]
key = "landfire.lf"
publisher = "USGS / USDA LANDFIRE"
canonical_url = "https://www.landfire.gov/data/lf2025"
terms_url = "https://www.landfire.gov/data/lf2025"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["Pin edition & domain; fuel/veg are modelled priors (256); reference plots restricted; disturbance tracks fiscal year"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "lf2025_veg_fuel_priors"
fields = ["EVT", "EVC", "EVH", "BPS", "FBFM40", "CBD", "CBH"]
method = "ModelBasedEstimate"

[[source]]
key = "fs.lcms"
publisher = "USDA Forest Service GTAC"
canonical_url = "https://data.fs.usda.gov/geodata/rastergateway/LCMS/"
terms_url = "https://data.fs.usda.gov/geodata/rastergateway/LCMS/"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["Fast/slow loss classes are not explicit harvest cause; CONUS ends September of final year (E258)"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "lcms_change_cover_use"
fields = ["CHANGE", "LANDCOVER", "LANDUSE"]
method = "ModelBasedEstimate"

[[source]]
key = "nrcs.ssurgo.wedge_template"
publisher = "USDA NRCS"
canonical_url = "https://sdmdataaccess.nrcs.usda.gov"
terms_url = "https://sdmdataaccess.nrcs.usda.gov"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["Retain component weights and SI species/basis; sparse forprod -> NotObservable (254); gNATSGO mixes resolutions"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "forprod"
fields = ["mukey", "cokey", "comppct_r", "siteindex_r", "plantsym"]
method = "ModelBasedEstimate"

[[source]]
key = "usgs.3dep"
publisher = "USGS National Map 3DEP"
canonical_url = "https://www.usgs.gov/3d-elevation-program/about-3dep-products-services"
terms_url = "https://www.usgs.gov/3d-elevation-program/about-3dep-products-services"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["Pin acquisition year, QL & tile footprint; MVC-0 coarse 30 m / 10 m DEM only"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "dem_seamless"
fields = ["elevation_m"]
method = "SensorRetrieval"

[[source]]
key = "fs.ecomap07"
publisher = "USDA Forest Service EDW"
canonical_url = "https://data.fs.usda.gov/geodata/edw/edw_resources/shp/S_USA.EcomapSubsections.zip"
terms_url = "https://data.fs.usda.gov/geodata/edw/edw_resources/shp/S_USA.EcomapSubsections.zip"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["Pin ECOMAP 2007 (1,233 features, EPSG:4269); EDW also lists Ecomap 2025"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "ecomap_subsections_2007"
fields = ["MAP_UNIT_S", "PROVINCE", "SECTION"]
method = "ModelBasedEstimate"

[[source]]
key = "census.tiger_roads"
publisher = "US Census Bureau"
canonical_url = "https://www.census.gov/geographies/mapping-files/time-series/geo/tiger-line-file.html"
terms_url = "https://www.census.gov/geographies/mapping-files/time-series/geo/tiger-line-file.html"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["MTFCC class only, no weight limits or surface class"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "tiger_roads_lines"
fields = ["LINEARID", "FULLNAME", "MTFCC"]
method = "AdministrativeReport"

[[source]]
key = "fs.edw_roads"
publisher = "USDA Forest Service EDW"
canonical_url = "https://data.fs.usda.gov/geodata/edw/datasets.php"
terms_url = "https://data.fs.usda.gov/geodata/edw/datasets.php"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["Canonical roads URL must come from reviewed Week-1 manifest row; never guessed"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "nfs_roads_lines"
fields = ["ID", "OPER_MAINT_LEVEL", "SURFACE_TYPE"]
method = "AdministrativeReport"
"#;

/// Candidate `FMT-DIALECT-1` row template for the `GATE-INT-FSQL-02` GeoPackage (`B3D-WP-03-55`):
/// `container = "gpkg"`, `crs`, `cells = "sqlite-literal"`, `absence = ["NULL"]`, required
/// `max_bytes`/`max_rows`, `role = "bytes"` for the geometry BLOB, and `Real` bit decoding for
/// `area_ha`. Committed `registries/dialects.toml` receives real rows once the GeoPackage is
/// captured in Week 1.
pub const CANDIDATE_GPKG_DIALECT_TOML: &str = r#"
[[dialect]]
dialect_id = "nrcs.ssurgo.mupolygon.gpkg.v1"
source_id = "nrcs.ssurgo"
vendor = "USDA NRCS"
version = "2026"
container = "gpkg"
cells = "sqlite-literal"
vintage = "2026"
crs = "EPSG:4269"
absence = ["NULL"]
suppressed = []
max_bytes = 268435456
max_rows = 2000000

[[dialect.column]]
source = "mukey"
role = "id"

[[dialect.column]]
source = "geom"
role = "bytes"

[[dialect.column]]
source = "area_ha"
role = "qty"
kind = "Area"
method = "nrcs.ssurgo.area.v2026"
unit = 10
bases = []
support = "Parcel"
"#;

/// Decode all candidate `BD-101` `[[source]]` rows with S0 `decode_sources_toml`.
pub fn canonical_rasters_soils_source_rows() -> Result<Vec<SourceRow>, Refusal> {
    decode_sources_toml(RASTERS_SOILS_SOURCES_TOML.as_bytes())
}

/// Logical source family for a `BD-101` manifest row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RasterSoilFamily {
    TreeMap,
    Landfire,
    Lcms,
    Ssurgo,
    Dem3Dep,
    Ecomap07,
    TigerRoads,
    EdwRoads,
    FallbackGpkg,
}

/// Classify a manifest `source_id` into its `BD-101` family.
pub fn classify_raster_soil_key(
    source_id: &str,
    fallback_gpkg_source_id: Option<&str>,
) -> Option<RasterSoilFamily> {
    if fallback_gpkg_source_id.is_some_and(|fb| fb == source_id) {
        return Some(RasterSoilFamily::FallbackGpkg);
    }
    if source_id == KEY_TREEMAP {
        Some(RasterSoilFamily::TreeMap)
    } else if source_id == KEY_LANDFIRE {
        Some(RasterSoilFamily::Landfire)
    } else if source_id == KEY_LCMS {
        Some(RasterSoilFamily::Lcms)
    } else if source_id.starts_with(KEY_SSURGO_PREFIX) {
        Some(RasterSoilFamily::Ssurgo)
    } else if source_id == KEY_3DEP || source_id.starts_with("usgs.3dep.") {
        Some(RasterSoilFamily::Dem3Dep)
    } else if source_id == KEY_ECOMAP07 {
        Some(RasterSoilFamily::Ecomap07)
    } else if source_id == KEY_TIGER_ROADS || source_id.starts_with("census.tiger_roads.") {
        Some(RasterSoilFamily::TigerRoads)
    } else if source_id == KEY_EDW_ROADS {
        Some(RasterSoilFamily::EdwRoads)
    } else {
        None
    }
}

/// One admitted `BD-101` spatial/soil/terrain/road release.
#[derive(Clone, Debug, PartialEq)]
pub struct AdmittedRasterSoilRelease {
    pub family: RasterSoilFamily,
    pub source_key: String,
    pub release: String,
    pub receipt: MirrorReceipt,
    pub record: DataSourceRecord,
    pub storage: StoredObjectRef,
}

/// GeoPackage reference delivered to `BD-113` (`GATE-INT-FSQL-02`, `B3D-WP-03-32`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpkgNomination {
    pub source_id: String,
    pub release: String,
    pub from_nrcs_ssurgo: bool,
    pub cas_root: Digest32,
    pub gpkg_members: Vec<(String, Sha256)>,
}

/// Per-run configuration for [`admit_rasters_soils`].
#[derive(Clone, Debug, Default)]
pub struct RasterSoilConfig {
    /// Allowed 3DEP DEM tile identifiers named in the manifest (when non-empty, a DEM tile
    /// release/member outside this set is NOT admitted and stays Pending/268).
    pub allowed_dem_tiles: BTreeSet<String>,
    /// Pre-built `FMT-COVMASK-1` roots + decoded masks keyed by `(source_id, release)`.
    /// Mandatory for SSURGO (`product_id = Some("forprod")`).
    pub coverage_masks: BTreeMap<(String, String), (Digest32, CoverageMask)>,
    /// True if NRCS publishes a wedge SSURGO GeoPackage (`[U]`, verified at capture);
    /// when false, `fallback_gpkg_source_id` supplies the Data Lead's named GeoPackage row.
    pub nrcs_gpkg_available: bool,
    pub fallback_gpkg_source_id: Option<String>,
    /// Optional product overrides (e.g. negative tests verifying a planted `DirectMeasurement`
    /// LANDFIRE product refuses `FFOREST-REF-256`).
    pub product_overrides: BTreeMap<(String, String), Vec<ProductRecord>>,
    /// When `true`, reject a missing SSURGO `coverage_mask_ref` with `Err(REF_254)` immediately
    /// instead of downgrading to `Pending/268`.
    pub strict_ssurgo_mask_error: bool,
}

/// Outcome of [`admit_rasters_soils`].
#[derive(Clone, Debug, PartialEq)]
pub struct RasterSoilAdmissionReport {
    pub admitted: Vec<AdmittedRasterSoilRelease>,
    pub pending: Vec<PendingAdmission>,
    /// Manifest rows ignored because they were not named in the reviewed `m0_week1_selection.md`.
    pub skipped_unnamed: Vec<(String, String)>,
    /// Nominated GeoPackage for `BD-113` (`GATE-INT-FSQL-02`), if admitted.
    pub fsql02_gpkg: Option<GpkgNomination>,
}

/// Validate that every LANDFIRE product uses `ModelBasedEstimate` (or `Imputation`/`Simulation`),
/// refusing `FFOREST-REF-256` (exit 3) on any planted `DirectMeasurement` prior.
pub fn validate_landfire_products(products: &[ProductRecord]) -> Result<(), Refusal> {
    if products.is_empty() {
        return Err(
            Refusal::at(REF_256, "rasters_soils.landfire.missing_products")
                .expect("owned refusal 256"),
        );
    }
    for p in products {
        if !matches!(
            p.method,
            EvidenceMethod::ModelBasedEstimate
                | EvidenceMethod::Imputation
                | EvidenceMethod::Simulation
        ) {
            return Err(
                Refusal::at(REF_256, "rasters_soils.landfire.prior_marked_measured")
                    .expect("owned refusal 256"),
            );
        }
    }
    Ok(())
}

/// Validate TreeMap single-pixel truth check via `BD-096` / S0 [`admits_stand_prior`] (`255`).
pub fn check_treemap_use(
    product: &ProductRecord,
    single_pixel_stand_truth: bool,
) -> Result<(), Refusal> {
    admits_stand_prior(product, single_pixel_stand_truth)
}

/// Admit `BD-101` pre-captured `BD-115` releases into CAS behind `m0_week1_selection.md` review,
/// exact release-label pins, mandatory SSURGO `FMT-COVMASK-1` binding, LANDFIRE prior guard
/// (`256`), App. E.1 rules 3 & 4 (`unverified terms -> T3 custody/`), and `GATE-INT-FSQL-02`
/// GeoPackage nomination.
pub fn admit_rasters_soils(
    manifest: &[ManifestRow],
    selection: &BTreeMap<(String, String), SelectionLine>,
    captures: &BTreeMap<(String, String), CapturedRelease>,
    config: &RasterSoilConfig,
    mirror_root: &Path,
    custody_root: &Path,
) -> Result<RasterSoilAdmissionReport, Refusal> {
    let catalog: BTreeMap<String, SourceRow> = canonical_rasters_soils_source_rows()?
        .into_iter()
        .map(|r| (r.key.clone(), r))
        .collect();

    let mut ordered: Vec<&ManifestRow> = manifest.iter().collect();
    ordered.sort_by(|a, b| a.source_id.cmp(&b.source_id).then_with(|| a.release.cmp(&b.release)));

    let mut admitted = Vec::new();
    let mut pending = Vec::new();
    let mut skipped_unnamed = Vec::new();
    let mut fsql02_gpkg: Option<GpkgNomination> = None;

    for row in ordered {
        let Some(family) =
            classify_raster_soil_key(&row.source_id, config.fallback_gpkg_source_id.as_deref())
        else {
            continue;
        };
        let key = (row.source_id.clone(), row.release.clone());

        // B3D-WP-03-13: a source not named in the reviewed selection file is never captured.
        let Some(sel) = selection.get(&key) else {
            skipped_unnamed.push(key);
            continue;
        };

        let deps = if matches!(family, RasterSoilFamily::Ssurgo | RasterSoilFamily::FallbackGpkg) {
            HELD_GPKG_CONSUMERS
        } else {
            HELD_LANDBASE_CONSUMERS
        };

        if row.url.trim().is_empty() || !sel.has_verified_date() {
            pending.push(pending_268(
                &row.source_id,
                &row.release,
                "unverified or missing publisher URL",
                deps,
            ));
            continue;
        }

        // Exact pinned release label check on pinned families.
        if let Some(expected_rel) = pinned_release_for_family(family)
            && row.release != expected_rel
        {
            pending.push(pending_268(
                &row.source_id,
                &row.release,
                format!("release '{}' does not match pinned '{expected_rel}'", row.release),
                deps,
            ));
            continue;
        }

        // 3DEP DEM tile list check (B3D-WP-04-41).
        if family == RasterSoilFamily::Dem3Dep
            && !config.allowed_dem_tiles.is_empty()
            && !config.allowed_dem_tiles.contains(&row.release)
        {
            pending.push(pending_268(
                &row.source_id,
                &row.release,
                "DEM tile outside manifest tile list",
                deps,
            ));
            continue;
        }

        let Some(cap) = captures.get(&key) else {
            pending.push(pending_268(
                &row.source_id,
                &row.release,
                "Week-1 capture missing or fetch failed",
                deps,
            ));
            continue;
        };

        // Captured release label must match the manifest's exact release label.
        if cap.release != row.release {
            pending.push(pending_268(
                &row.source_id,
                &row.release,
                format!(
                    "captured release '{}' differs from manifest '{}'",
                    cap.release, row.release
                ),
                deps,
            ));
            continue;
        }
        if let Some(expected_rel) = pinned_release_for_family(family)
            && cap.release != expected_rel
        {
            pending.push(pending_268(
                &row.source_id,
                &row.release,
                format!("captured release '{}' differs from pinned '{expected_rel}'", cap.release),
                deps,
            ));
            continue;
        }

        let template_key = template_key_for_family(family);
        let src_template = catalog.get(template_key);
        let products = if let Some(ov) = config.product_overrides.get(&key) {
            ov.clone()
        } else if let Some(t) = src_template {
            t.products.clone()
        } else {
            vec![ProductRecord {
                product_id: "gpkg_fallback_layers".into(),
                fields: vec!["mukey".into(), "geom".into()],
                method: EvidenceMethod::AdministrativeReport,
                error_model: None,
                lineage: BTreeSet::new(),
                native: None,
            }]
        };

        if family == RasterSoilFamily::Landfire {
            validate_landfire_products(&products)?;
        }

        let versioned_id = format!("{}.{}", row.source_id, row.release);
        let mask_entry = config.coverage_masks.get(&key);
        let coverage_mask_ref = mask_entry.map(|(root, _)| *root);

        if family == RasterSoilFamily::Ssurgo && mask_entry.is_none() {
            if config.strict_ssurgo_mask_error {
                return Err(
                    Refusal::at(REF_254, "rasters_soils.ssurgo.missing_coverage_mask_ref")
                        .expect("owned refusal 254"),
                );
            }
            pending.push(pending_268(
                &row.source_id,
                &row.release,
                "SSURGO missing mandatory FMT-COVMASK-1 coverage_mask_ref (254)",
                deps,
            ));
            continue;
        }

        // Enforce App. E.1 rules 3 & 4: unverified terms stay T3 FactsOnlyNoRawExport.
        let claimed_licence = src_template
            .map_or(LicenceTier::T1PublicDomain, |t| t.licence.clone());
        let licence = resolve_licence_e1(claimed_licence, cap.terms_verified_no_third_party);
        let is_t3 = matches!(licence, LicenceTier::T3IsolatedOrFactsOnly { .. });
        let protected = is_t3 || row.protected || sel.tier.is_protected();

        let (receipt, storage) =
            verify_and_store_capture(mirror_root, custody_root, cap, protected)?;

        let record = DataSourceRecord {
            source_id: versioned_id,
            canonical_url: row.url.clone(),
            retrieved: cap.retrieved,
            content_sha256: receipt.content_sha256,
            terms_url: cap.terms_url.clone(),
            terms_sha256: cap.terms_sha256,
            vintage_tag: row.release.clone(),
            products,
            coverage_mask_ref,
            licence,
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: dialect_id_for_family(family).to_owned(),
        };
        record.validate()?;

        if family == RasterSoilFamily::Ssurgo {
            let mask_opt = mask_entry.map(|(_, m)| m);
            verify_mask_binding(&record, Some("forprod"), mask_opt)?;
        }

        // GATE-INT-FSQL-02 GeoPackage nomination (B3D-WP-03-32).
        let gpkg_members: Vec<(String, Sha256)> = receipt
            .members
            .iter()
            .filter(|(p, _)| p.to_ascii_lowercase().ends_with(".gpkg"))
            .cloned()
            .collect();
        if config.nrcs_gpkg_available
            && family == RasterSoilFamily::Ssurgo
            && !gpkg_members.is_empty()
            && fsql02_gpkg.is_none()
        {
            fsql02_gpkg = Some(GpkgNomination {
                source_id: row.source_id.clone(),
                release: row.release.clone(),
                from_nrcs_ssurgo: true,
                cas_root: storage.cas_root,
                gpkg_members,
            });
        } else if !config.nrcs_gpkg_available
            && family == RasterSoilFamily::FallbackGpkg
            && !gpkg_members.is_empty()
        {
            fsql02_gpkg = Some(GpkgNomination {
                source_id: row.source_id.clone(),
                release: row.release.clone(),
                from_nrcs_ssurgo: false,
                cas_root: storage.cas_root,
                gpkg_members,
            });
        }

        admitted.push(AdmittedRasterSoilRelease {
            family,
            source_key: row.source_id.clone(),
            release: row.release.clone(),
            receipt,
            record,
            storage,
        });
    }

    admitted.sort_by(|a, b| {
        a.source_key
            .cmp(&b.source_key)
            .then_with(|| a.release.cmp(&b.release))
    });
    pending.sort_by(|a, b| {
        a.source_id
            .cmp(&b.source_id)
            .then_with(|| a.release.cmp(&b.release))
    });

    Ok(RasterSoilAdmissionReport {
        admitted,
        pending,
        skipped_unnamed,
        fsql02_gpkg,
    })
}

/// Produce and store a `FMT-COVMASK-1` coverage mask for SSURGO / LANDFIRE / LCMS through the
/// mirror role's pinned FF-ORA GDAL row (`B3D-WP-03-86`). Refuses `FFOREST-REF-526` (exit 6) on
/// version or binary SHA-256 mismatch and writes no object.
pub fn produce_extent_mask_gdal(
    cas: &IngestCasStore,
    pin: &OraclePin,
    extractor: &dyn GdalMaskExtractor,
    req: &MaskBuildRequest<'_>,
) -> Result<MaskCasArtifact, Refusal> {
    build_mask_via_pinned_gdal(cas, pin, extractor, req)
}

/// Store an already-extracted WKT list as sorted, unique `FMT-COVMASK-1` in `cas`.
pub fn store_ssurgo_forprod_mask(
    cas: &IngestCasStore,
    source_id: &str,
    crs: &str,
    raw_wkts: &[String],
) -> Result<(CoverageMask, Digest32), Refusal> {
    store_coverage_mask(cas, source_id, Some("forprod"), crs, raw_wkts)
}

/// Read one GeoPackage user table via `sources::read_table` and bind columns to a `gpkg`
/// [`DialectRow`], returning `EmittedCell::Bytes` for `role = "bytes"` and `EmittedCell::Real`
/// IEEE-754 bits for `REAL` columns (`B3D-WP-03-55`).
pub fn read_gpkg_user_table(
    reader: &dyn TableReader,
    table_name: &str,
    dialect: &DialectRow,
) -> Result<Vec<Vec<CellOutcome>>, Refusal> {
    let tbl = read_table(reader, table_name)?;
    let mut col_indices = Vec::with_capacity(dialect.columns.len());
    for dc in &dialect.columns {
        let pos = tbl
            .columns
            .iter()
            .position(|c| c == &dc.source)
            .ok_or_else(|| {
                Refusal::at(REF_218, "rasters_soils.gpkg.missing_column")
                    .expect("owned refusal 218")
            })?;
        col_indices.push(pos);
    }
    let mut out = Vec::with_capacity(tbl.rows.len());
    for (idx, row) in tbl.rows.iter().enumerate() {
        let mut cells = Vec::with_capacity(dialect.columns.len());
        for (dc, &pos) in dialect.columns.iter().zip(&col_indices) {
            let val = row.get(pos).ok_or_else(|| {
                Refusal::at(REF_218, "rasters_soils.gpkg.row_width").expect("owned refusal 218")
            })?;
            cells.push(sql_value_to_cell(dc, val, dialect, idx as u64)?);
        }
        out.push(cells);
    }
    Ok(out)
}

/// Parse [`CANDIDATE_GPKG_DIALECT_TOML`] against the embedded `registries/units.toml`.
pub fn parse_candidate_gpkg_dialects() -> Result<DialectRegistry, Refusal> {
    let units = fforest_core::units::UnitRegistry::embedded()
        .map_err(|_| Refusal::at(REF_218, "rasters_soils.units.embedded").expect("owned 218"))?;
    crate::dialects::parse_bytes(
        "candidate_gpkg_dialects.toml",
        CANDIDATE_GPKG_DIALECT_TOML.as_bytes(),
        &units,
    )
}

/// Extract emitted cell variants helper check for callers verifying geometry bytes.
pub fn cell_is_bytes(cell: &CellOutcome) -> bool {
    matches!(cell, CellOutcome::Emitted(EmittedCell::Bytes(_)))
}

fn pinned_release_for_family(f: RasterSoilFamily) -> Option<&'static str> {
    match f {
        RasterSoilFamily::TreeMap => Some(PINNED_TREEMAP_RELEASE),
        RasterSoilFamily::Landfire => Some(PINNED_LANDFIRE_RELEASE),
        RasterSoilFamily::Lcms => Some(PINNED_LCMS_RELEASE),
        RasterSoilFamily::Ecomap07 => Some(PINNED_ECOMAP_RELEASE),
        _ => None,
    }
}

fn template_key_for_family(f: RasterSoilFamily) -> &'static str {
    match f {
        RasterSoilFamily::TreeMap => KEY_TREEMAP,
        RasterSoilFamily::Landfire => KEY_LANDFIRE,
        RasterSoilFamily::Lcms => KEY_LCMS,
        RasterSoilFamily::Ssurgo => "nrcs.ssurgo.wedge_template",
        RasterSoilFamily::Dem3Dep => KEY_3DEP,
        RasterSoilFamily::Ecomap07 => KEY_ECOMAP07,
        RasterSoilFamily::TigerRoads => KEY_TIGER_ROADS,
        RasterSoilFamily::EdwRoads => KEY_EDW_ROADS,
        RasterSoilFamily::FallbackGpkg => "fallback.gpkg",
    }
}

fn dialect_id_for_family(f: RasterSoilFamily) -> &'static str {
    match f {
        RasterSoilFamily::TreeMap => "fs.treemap.cog.v1",
        RasterSoilFamily::Landfire => "landfire.lf.cog.v1",
        RasterSoilFamily::Lcms => "fs.lcms.cog.v1",
        RasterSoilFamily::Ssurgo => "nrcs.ssurgo.mupolygon.gpkg.v1",
        RasterSoilFamily::Dem3Dep => "usgs.3dep.cog.v1",
        RasterSoilFamily::Ecomap07 => "fs.ecomap07.shp.v1",
        RasterSoilFamily::TigerRoads => "census.tiger_roads.shp.v1",
        RasterSoilFamily::EdwRoads => "fs.edw_roads.shp.v1",
        RasterSoilFamily::FallbackGpkg => "data_lead.fallback.gpkg.v1",
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use fforest_core::data_contract::{IsolationBoundary, decode};
    use fforest_core::ids::MethodEditionId;
    use fforest_core::refusal::{REF_218, REF_254, REF_255, REF_256, REF_526};
    use fforest_core::sha256::sha256;
    use fforest_core::time::{ForestTime, RecordTime, TimeEvidence, TimeSource};
    use fforest_core::units::{BasisSet, MeasurandId, QuantityKind};

    use super::*;
    use crate::compile::{ObservationClaim, admits_measured_field};
    use crate::sources::fiadb::SnapshotDatabase;
    use crate::sources::week1::{
        GdalProbe, StorageZone, dir_contains_bytes, parse_selection_markdown,
    };
    use crate::sources::{SqlValue, TableData};

    fn tmp_dir(tag: &str) -> PathBuf {
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "fforest-bd101-{tag}-{}-{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn fixed_time() -> RecordTime {
        let t = ForestTime::from_micros(1_772_323_200_000_000);
        RecordTime {
            lo: t,
            hi: t,
            evidence: TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        }
    }

    fn mk_cap(
        sid: &str,
        rel: &str,
        url: &str,
        payload: &[u8],
        verified_terms: bool,
        members: Vec<(&str, &[u8])>,
    ) -> CapturedRelease {
        CapturedRelease {
            source_id: sid.into(),
            release: rel.into(),
            canonical_url: url.into(),
            terms_url: url.into(),
            terms_sha256: sha256(b"federal-terms"),
            terms_verified_no_third_party: verified_terms,
            expected_content_sha256: sha256(payload),
            raw_bytes: payload.to_vec(),
            members: members
                .into_iter()
                .map(|(p, b)| (p.to_owned(), sha256(b)))
                .collect(),
            headers_sha256: sha256(b"HTTP/2 200\n"),
            http_status: 200,
            tool: "curl".into(),
            argv: vec!["curl".into(), "-fsSL".into()],
            retrieved: fixed_time(),
        }
    }

    type SelectionMap = BTreeMap<(String, String), SelectionLine>;
    type CaptureMap = BTreeMap<(String, String), CapturedRelease>;
    type MemberSpec<'a> = (&'a str, &'a [u8]);
    type RowSpec<'a> = (&'a str, &'a str, &'a str, &'a str, Vec<MemberSpec<'a>>);

    fn build_eight_source_fixture(
        cas_dir: &Path,
    ) -> (Vec<ManifestRow>, SelectionMap, CaptureMap, RasterSoilConfig) {
        let terms_sha = sha256(b"federal-terms");
        let rows_spec: Vec<RowSpec<'_>> = vec![
            (KEY_TREEMAP, PINNED_TREEMAP_RELEASE, "https://doi.org/10.2737/RDS-2026-0038", "T1", vec![("TreeMap2023.tif", b"tm-tif")]),
            (KEY_LANDFIRE, PINNED_LANDFIRE_RELEASE, "https://www.landfire.gov/data/lf2025", "T1", vec![("LF2025_EVT.tif", b"lf-tif")]),
            (KEY_LCMS, PINNED_LCMS_RELEASE, "https://data.fs.usda.gov/geodata/rastergateway/LCMS/", "T1", vec![("LCMS_2025.tif", b"lcms-tif")]),
            ("nrcs.ssurgo.tx403", "2026-FY", "https://sdmdataaccess.nrcs.usda.gov/tx403.zip", "T1", vec![("tx403.gpkg", b"ssurgo-gpkg-bytes")]),
            (KEY_3DEP, "n32w094-10m", "https://www.usgs.gov/3d-elevation-program/n32w094.tif", "T1", vec![("n32w094.tif", b"dem-tif")]),
            (KEY_ECOMAP07, PINNED_ECOMAP_RELEASE, "https://data.fs.usda.gov/geodata/edw/edw_resources/shp/S_USA.EcomapSubsections.zip", "T1", vec![("S_USA.EcomapSubsections.shp", b"eco-shp")]),
            (KEY_TIGER_ROADS, "2025-tx403", "https://www.census.gov/tiger/tl_2025_48403_roads.zip", "T1", vec![("tl_2025_48403_roads.shp", b"tiger-shp")]),
            (KEY_EDW_ROADS, "2026-01", "https://data.fs.usda.gov/geodata/edw/nfs_roads.zip", "T1", vec![("S_USA.RoadCore.shp", b"edw-shp")]),
        ];

        let mut manifest = Vec::new();
        let mut md = String::new();
        let mut caps = BTreeMap::new();
        for (sid, rel, url, tier, members) in rows_spec {
            let payload = format!("ARCHIVE-{sid}-{rel}").into_bytes();
            manifest.push(ManifestRow {
                source_id: sid.into(),
                url: url.into(),
                release: rel.into(),
                terms_sha256: terms_sha,
                terms_url: Some(url.into()),
                protected: false,
            });
            md.push_str(&format!(
                "- {sid} {rel} | tier={tier} | verified=2026-11-28 | reviewed fixture row\n"
            ));
            caps.insert(
                (sid.into(), rel.into()),
                mk_cap(sid, rel, url, &payload, true, members),
            );
        }

        let cas = IngestCasStore::new(cas_dir);
        let (mask, mask_root) = store_ssurgo_forprod_mask(
            &cas,
            "nrcs.ssurgo.tx403.2026-FY",
            "EPSG:4269",
            &["POLYGON ((-94 31, -93 31, -93 32, -94 32, -94 31))".into()],
        )
        .unwrap();

        let mut cfg = RasterSoilConfig {
            nrcs_gpkg_available: true,
            strict_ssurgo_mask_error: false,
            ..RasterSoilConfig::default()
        };
        cfg.allowed_dem_tiles.insert("n32w094-10m".into());
        cfg.coverage_masks.insert(
            ("nrcs.ssurgo.tx403".into(), "2026-FY".into()),
            (mask_root, mask),
        );

        (manifest, parse_selection_markdown(&md), caps, cfg)
    }

    struct StubGdal {
        version: String,
        bin_sha: Sha256,
        wkts: Vec<String>,
    }

    impl GdalMaskExtractor for StubGdal {
        fn probe(&self, _pin: &OraclePin) -> Result<GdalProbe, Refusal> {
            Ok(GdalProbe {
                version: self.version.clone(),
                binary_sha256: self.bin_sha,
            })
        }
        fn extract_wkt(
            &self,
            pin: &OraclePin,
            extent_layer_ref: &str,
            native_crs: &str,
        ) -> Result<(Vec<String>, Vec<String>), Refusal> {
            Ok((
                vec![
                    pin.tool.clone(),
                    "-f".into(),
                    "WKT".into(),
                    "-t_srs".into(),
                    native_crs.into(),
                    extent_layer_ref.into(),
                ],
                self.wkts.clone(),
            ))
        }
    }

    #[test]
    fn admits_four_releases() {
        let root = tmp_dir("admit8");
        let (m, sel, caps, cfg) = build_eight_source_fixture(&root.join("mirror"));
        let rep = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        assert_eq!(rep.admitted.len(), 8);
        assert!(rep.pending.is_empty());
        assert!(rep.skipped_unnamed.is_empty());
        for a in &rep.admitted {
            assert!(!a.receipt.members.is_empty());
            assert_eq!(a.record.content_sha256, a.receipt.content_sha256);
            assert_eq!(a.record.terms_sha256, a.receipt.terms_sha256);
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn pending_release_268_holds() {
        let root = tmp_dir("pend");
        let (m, sel, mut caps, cfg) = build_eight_source_fixture(&root.join("mirror"));
        // Restrict to the 4 original sources and drop LCMS to verify 3 admitted + 1 Pending holding dependents.
        let m4: Vec<ManifestRow> = m.into_iter().take(4).collect();
        caps.remove(&(KEY_LCMS.into(), PINNED_LCMS_RELEASE.into()));
        let rep = admit_rasters_soils(&m4, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        assert_eq!(rep.admitted.len(), 3);
        assert_eq!(rep.pending.len(), 1);
        assert_eq!(rep.pending[0].source_id, KEY_LCMS);
        assert_eq!(rep.pending[0].refusal_code, 268);
        assert_eq!(rep.pending[0].exit_code, 5);
        assert!(rep.pending[0].held_dependents.contains(&"BD-130".to_owned()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ssurgo_requires_mask() {
        let root = tmp_dir("ssurgomask");
        let (m, sel, caps, mut cfg) = build_eight_source_fixture(&root.join("mirror"));
        cfg.coverage_masks.clear();
        cfg.strict_ssurgo_mask_error = true;
        let err = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap_err();
        assert_eq!(err.code(), REF_254);
        assert_eq!(err.exit().0, 3);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn landfire_products_are_priors() {
        let root = tmp_dir("lfprior");
        let (m, sel, caps, mut cfg) = build_eight_source_fixture(&root.join("mirror"));
        // Normal catalog product passes and refuses measured-field admission with 256.
        let rows = canonical_rasters_soils_source_rows().unwrap();
        let lf = rows.iter().find(|r| r.key == KEY_LANDFIRE).unwrap();
        validate_landfire_products(&lf.products).unwrap();
        let mid = MeasurandId::new(
            QuantityKind::Count,
            MethodEditionId::new("lf.evt.2025").unwrap(),
            BasisSet::new(),
        )
        .unwrap();
        let claim = ObservationClaim {
            measurand: &mid,
            single_pixel_stand_truth: false,
            evalid: None,
            multiple_evalids: false,
        };
        assert_eq!(
            admits_measured_field(&lf.products[0], "EVT", &claim).unwrap_err().code(),
            REF_256
        );

        // Planted DirectMeasurement product override refuses 256 at admission.
        cfg.product_overrides.insert(
            (KEY_LANDFIRE.into(), PINNED_LANDFIRE_RELEASE.into()),
            vec![ProductRecord {
                product_id: "planted_lf_measured".into(),
                fields: vec!["EVT".into()],
                method: EvidenceMethod::DirectMeasurement,
                error_model: None,
                lineage: BTreeSet::new(),
                native: None,
            }],
        );
        let err = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap_err();
        assert_eq!(err.code(), REF_256);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn treemap_aggregate_only() {
        let rows = canonical_rasters_soils_source_rows().unwrap();
        let tm = rows.iter().find(|r| r.key == KEY_TREEMAP).unwrap();
        assert_eq!(tm.products[0].method, EvidenceMethod::Imputation);
        check_treemap_use(&tm.products[0], false).unwrap();
        let err = check_treemap_use(&tm.products[0], true).unwrap_err();
        assert_eq!(err.code(), REF_255);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn unverified_terms_are_t3() {
        let root = tmp_dir("unvt3");
        let (m, sel, mut caps, cfg) = build_eight_source_fixture(&root.join("mirror"));
        caps.get_mut(&(KEY_TREEMAP.into(), PINNED_TREEMAP_RELEASE.into()))
            .unwrap()
            .terms_verified_no_third_party = false;
        let rep = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        let tm = rep.admitted.iter().find(|a| a.source_key == KEY_TREEMAP).unwrap();
        assert_eq!(
            tm.record.licence,
            LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 0,
            }
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ecomap_pinned_2007() {
        let root = tmp_dir("eco07");
        let (mut m, mut sel, mut caps, cfg) = build_eight_source_fixture(&root.join("mirror"));
        // Offer Ecomap 2025 under the ECOMAP07 row -> Pending/268.
        caps.get_mut(&(KEY_ECOMAP07.into(), PINNED_ECOMAP_RELEASE.into()))
            .unwrap()
            .release = "Ecomap 2025".into();
        // Add a DEM tile outside the manifest's allowed tile list -> Pending/268.
        let extra_tile = "n99w099-10m";
        m.push(ManifestRow {
            source_id: KEY_3DEP.into(),
            url: "https://www.usgs.gov/3dep/n99w099.tif".into(),
            release: extra_tile.into(),
            terms_sha256: sha256(b"federal-terms"),
            terms_url: None,
            protected: false,
        });
        let extra_sel = parse_selection_markdown(&format!(
            "- {KEY_3DEP} {extra_tile} | tier=T1 | verified=2026-11-28 | extra tile\n"
        ));
        sel.extend(extra_sel);
        caps.insert(
            (KEY_3DEP.into(), extra_tile.into()),
            mk_cap(KEY_3DEP, extra_tile, "https://www.usgs.gov/3dep/n99w099.tif", b"tile", true, vec![]),
        );
        let rep = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        assert!(rep.pending.iter().any(|p| p.source_id == KEY_ECOMAP07 && p.refusal_code == 268));
        assert!(rep.pending.iter().any(|p| p.source_id == KEY_3DEP && p.release == extra_tile && p.refusal_code == 268));
        assert!(!rep.admitted.iter().any(|a| a.source_key == KEY_ECOMAP07));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn exact_release_label() {
        let root = tmp_dir("exactrel");
        let (m, sel, mut caps, cfg) = build_eight_source_fixture(&root.join("mirror"));
        caps.get_mut(&(KEY_LANDFIRE.into(), PINNED_LANDFIRE_RELEASE.into()))
            .unwrap()
            .release = "LF 2024".into();
        let rep = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        assert!(!rep.admitted.iter().any(|a| a.source_key == KEY_LANDFIRE));
        assert!(rep.pending.iter().any(|p| p.source_id == KEY_LANDFIRE && p.refusal_code == 268));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tamper_218() {
        let root = tmp_dir("tamper");
        let (m, sel, mut caps, cfg) = build_eight_source_fixture(&root.join("mirror"));
        caps.get_mut(&(KEY_LCMS.into(), PINNED_LCMS_RELEASE.into()))
            .unwrap()
            .raw_bytes[0] ^= 0x5a;
        let err = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn gpkg_named_for_fsql02() {
        let root = tmp_dir("gpkg");
        let (mut m, mut sel, mut caps, mut cfg) = build_eight_source_fixture(&root.join("mirror"));
        let rep = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        let nom = rep.fsql02_gpkg.expect("SSURGO gpkg nominated");
        assert!(nom.from_nrcs_ssurgo);
        assert_eq!(nom.source_id, "nrcs.ssurgo.tx403");
        assert_eq!(nom.gpkg_members[0].0, "tx403.gpkg");

        // When NRCS GeoPackage is unavailable, Data Lead's named fallback row is recorded.
        cfg.nrcs_gpkg_available = false;
        cfg.fallback_gpkg_source_id = Some("usgs.nhd.wedge_gpkg".into());
        m.push(ManifestRow {
            source_id: "usgs.nhd.wedge_gpkg".into(),
            url: "https://example.gov/nhd_wedge.zip".into(),
            release: "2026-01".into(),
            terms_sha256: sha256(b"federal-terms"),
            terms_url: None,
            protected: false,
        });
        sel.extend(parse_selection_markdown(
            "- usgs.nhd.wedge_gpkg 2026-01 | tier=T1 | verified=2026-11-28 | fallback gpkg\n",
        ));
        caps.insert(
            ("usgs.nhd.wedge_gpkg".into(), "2026-01".into()),
            mk_cap(
                "usgs.nhd.wedge_gpkg",
                "2026-01",
                "https://example.gov/nhd_wedge.zip",
                b"FALLBACK-GPKG-ZIP",
                true,
                vec![("nhd_wedge.gpkg", b"nhd-bytes")],
            ),
        );
        let rep2 = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror2"), &root.join("custody2"))
            .unwrap();
        let fb = rep2.fsql02_gpkg.expect("fallback gpkg nominated");
        assert!(!fb.from_nrcs_ssurgo);
        assert_eq!(fb.source_id, "usgs.nhd.wedge_gpkg");
        assert_eq!(fb.gpkg_members[0].0, "nhd_wedge.gpkg");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn gpkg_dialect_rows() {
        let reg = parse_candidate_gpkg_dialects().unwrap();
        let row = reg.get("nrcs.ssurgo.mupolygon.gpkg.v1").unwrap();
        assert_eq!(row.crs.as_deref(), Some("EPSG:4269"));
        assert!(row.max_bytes > 0 && row.max_rows > 0);
        let mut db = SnapshotDatabase::default();
        let wkb = vec![0x47, 0x50, 0x00, 0x01, 0xab, 0xcd];
        let area_bits = 12.375_f64.to_bits();
        db.tables.insert(
            "mupolygon".into(),
            TableData {
                columns: vec!["mukey".into(), "geom".into(), "area_ha".into()],
                rows: vec![
                    vec![
                        SqlValue::Text("48403-1".into()),
                        SqlValue::Blob(wkb.clone()),
                        SqlValue::RealBits(area_bits),
                    ],
                    vec![SqlValue::Text("48403-2".into()), SqlValue::Null, SqlValue::Null],
                ],
            },
        );
        let emitted = read_gpkg_user_table(&db, "mupolygon", row).unwrap();
        assert_eq!(emitted.len(), 2);
        assert!(cell_is_bytes(&emitted[0][1]));
        assert_eq!(emitted[0][1], CellOutcome::Emitted(EmittedCell::Bytes(wkb)));
        assert_eq!(emitted[0][2], CellOutcome::Emitted(EmittedCell::Real(area_bits)));
        assert_eq!(emitted[1][2], CellOutcome::NotObservable);
    }

    #[test]
    fn covmask_round_trip() {
        let root = tmp_dir("covmask");
        let cas = IngestCasStore::new(root.join("cas"));
        let wkt_b = "POLYGON ((10 0, 11 0, 11 1, 10 1, 10 0))".to_owned();
        let wkt_a = "POLYGON ((0 0, 1 0, 1 1, 0 1, 0 0))".to_owned();
        let (mask, mask_root) = store_ssurgo_forprod_mask(
            &cas,
            "nrcs.ssurgo.tx403.2026-FY",
            "EPSG:4269",
            &[wkt_b.clone(), wkt_a.clone(), wkt_a.clone()],
        )
        .unwrap();
        assert_eq!(mask.covered, vec![wkt_a, wkt_b]);
        let stored_bytes = cas.get_bytes(mask_root, 1 << 20).unwrap();
        let decoded: CoverageMask = decode(&stored_bytes).unwrap();
        assert_eq!(decoded, mask);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn source_rows_added() {
        let rows = canonical_rasters_soils_source_rows().unwrap();
        assert_eq!(rows.len(), 8);
        for key in [KEY_TREEMAP, KEY_LANDFIRE, KEY_LCMS, "nrcs.ssurgo.wedge_template", KEY_3DEP, KEY_ECOMAP07, KEY_TIGER_ROADS, KEY_EDW_ROADS] {
            assert!(rows.iter().any(|r| r.key == key), "missing key {key}");
        }
        let root = tmp_dir("srcids");
        let (m, sel, caps, cfg) = build_eight_source_fixture(&root.join("mirror"));
        let rep = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        for a in &rep.admitted {
            assert_eq!(a.record.source_id, format!("{}.{}", a.source_key, a.record.vintage_tag));
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn protected_in_custody() {
        let root = tmp_dir("cust");
        let (m, sel, mut caps, cfg) = build_eight_source_fixture(&root.join("mirror"));
        let secret = b"LANDFIRE-UNVERIFIED-T3-SECRET-RASTER-BYTES";
        let lf = caps.get_mut(&(KEY_LANDFIRE.into(), PINNED_LANDFIRE_RELEASE.into())).unwrap();
        lf.terms_verified_no_third_party = false;
        lf.raw_bytes = secret.to_vec();
        lf.expected_content_sha256 = sha256(secret);

        let mirror = root.join("mirror");
        let custody = root.join("custody");
        let rep = admit_rasters_soils(&m, &sel, &caps, &cfg, &mirror, &custody).unwrap();
        let lf_adm = rep.admitted.iter().find(|a| a.source_key == KEY_LANDFIRE).unwrap();
        assert_eq!(lf_adm.storage.zone, StorageZone::Custody);
        assert!(lf_adm.storage.custody_locator_rel_path.is_some());
        assert!(!dir_contains_bytes(&mirror, secret));
        assert!(dir_contains_bytes(&custody, secret));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn unnamed_row_not_captured() {
        let root = tmp_dir("unnamed");
        let (m, mut sel, caps, cfg) = build_eight_source_fixture(&root.join("mirror"));
        sel.remove(&(KEY_EDW_ROADS.into(), "2026-01".into()));
        let rep = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        assert_eq!(rep.admitted.len(), 7);
        assert_eq!(rep.skipped_unnamed, vec![(KEY_EDW_ROADS.into(), "2026-01".into())]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn mask_via_pinned_gdal() {
        let root = tmp_dir("gdalok");
        let cas = IngestCasStore::new(root.join("cas"));
        let bin_sha = sha256(b"ogr2ogr-3.9.2");
        let pin = OraclePin {
            tool: "ogr2ogr".into(),
            path: PathBuf::from("/usr/bin/ogr2ogr"),
            expected_version: "GDAL 3.9.2".into(),
            expected_sha256: bin_sha,
        };
        let stub = StubGdal {
            version: "GDAL 3.9.2".into(),
            bin_sha,
            wkts: vec![
                "POLYGON ((2 0, 3 0, 3 1, 2 1, 2 0))".into(),
                "POLYGON ((0 0, 1 0, 1 1, 0 1, 0 0))".into(),
                "POLYGON ((0 0, 1 0, 1 1, 0 1, 0 0))".into(),
            ],
        };
        let art = produce_extent_mask_gdal(
            &cas,
            &pin,
            &stub,
            &MaskBuildRequest {
                extent_layer_ref: "tx403.gpkg:mupolygon",
                source_id: "nrcs.ssurgo.tx403.2026-FY",
                product_id: Some("forprod"),
                native_crs: "EPSG:4269",
                is_mirror_role: true,
            },
        )
        .unwrap();
        assert_eq!(art.mask.crs, "EPSG:4269");
        assert_eq!(art.mask.covered.len(), 2);
        assert!(art.mask.covered[0] < art.mask.covered[1]);
        let sidecar = String::from_utf8(cas.get_bytes(art.sidecar_root, 1 << 16).unwrap()).unwrap();
        assert!(sidecar.contains("ogr2ogr"));
        assert!(sidecar.contains(&art.output_sha256.to_string()));
        assert!(sidecar.contains("Transferred"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn mask_gdal_unpinned_526() {
        let root = tmp_dir("gdal526");
        let cas = IngestCasStore::new(root.join("cas"));
        let pin = OraclePin {
            tool: "ogr2ogr".into(),
            path: PathBuf::from("/usr/bin/ogr2ogr"),
            expected_version: "GDAL 3.9.2".into(),
            expected_sha256: sha256(b"ogr2ogr-3.9.2"),
        };
        let bad_ver = StubGdal {
            version: "GDAL 3.9.3".into(),
            bin_sha: pin.expected_sha256,
            wkts: vec!["POLYGON ((0 0, 1 0, 1 1, 0 1, 0 0))".into()],
        };
        let req = MaskBuildRequest {
            extent_layer_ref: "tx403.gpkg:mupolygon",
            source_id: "nrcs.ssurgo.tx403.2026-FY",
            product_id: Some("forprod"),
            native_crs: "EPSG:4269",
            is_mirror_role: true,
        };
        let e1 = produce_extent_mask_gdal(&cas, &pin, &bad_ver, &req).unwrap_err();
        assert_eq!(e1.code(), REF_526);
        assert_eq!(e1.exit().0, 6);

        let bad_sha = StubGdal {
            version: "GDAL 3.9.2".into(),
            bin_sha: sha256(b"tampered-ogr2ogr"),
            wkts: vec!["POLYGON ((0 0, 1 0, 1 1, 0 1, 0 0))".into()],
        };
        let e2 = produce_extent_mask_gdal(&cas, &pin, &bad_sha, &req).unwrap_err();
        assert_eq!(e2.code(), REF_526);
        // Zero objects written to CAS on mismatch.
        assert!(!root.join("cas").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prop_admission_idempotent() {
        let root = tmp_dir("propidem");
        let (m, sel, caps, cfg) = build_eight_source_fixture(&root.join("mirror"));
        let r1 = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        let r2 = admit_rasters_soils(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        assert_eq!(r1, r2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prop_order_independent() {
        let root = tmp_dir("propord");
        let (base_m, sel, caps, cfg) = build_eight_source_fixture(&root.join("m0"));
        let base = admit_rasters_soils(&base_m, &sel, &caps, &cfg, &root.join("m0"), &root.join("c0"))
            .unwrap();
        let mut seed = 0x5eed_0101_u64;
        for iter in 0..16 {
            let mut perm = base_m.clone();
            for i in (1..perm.len()).rev() {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let j = (seed as usize) % (i + 1);
                perm.swap(i, j);
            }
            let r = admit_rasters_soils(
                &perm,
                &sel,
                &caps,
                &cfg,
                &root.join(format!("m_{iter}")),
                &root.join(format!("c_{iter}")),
            )
            .unwrap();
            assert_eq!(r, base);
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prop_every_row_partitioned() {
        let root = tmp_dir("proppart");
        let (base_m, base_sel, base_caps, cfg) = build_eight_source_fixture(&root.join("seed"));
        // Drop arbitrary subsets of captures and confirm admitted + pending == selected count.
        for mask_bits in [0_usize, 1, 5, 19, 85, 255] {
            let mut caps = base_caps.clone();
            for (idx, row) in base_m.iter().enumerate() {
                if (mask_bits & (1 << idx)) != 0 {
                    caps.remove(&(row.source_id.clone(), row.release.clone()));
                }
            }
            let r = admit_rasters_soils(
                &base_m,
                &base_sel,
                &caps,
                &cfg,
                &root.join(format!("m_{mask_bits}")),
                &root.join(format!("c_{mask_bits}")),
            )
            .unwrap();
            assert_eq!(r.admitted.len() + r.pending.len(), base_m.len());
            let mut seen = BTreeSet::new();
            for a in &r.admitted {
                assert!(seen.insert((a.source_key.clone(), a.release.clone())));
            }
            for p in &r.pending {
                assert!(seen.insert((p.source_id.clone(), p.release.clone())));
            }
        }
        let _ = fs::remove_dir_all(&root);
    }
}
