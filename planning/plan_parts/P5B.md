## 33. Public-data lane: sources, mirrors, licence tiers, confidentiality, validation corpora

### 33.1 What it owns and decisions served

Owns US/Canada data ingestion, mirroring, vintage freezing, licence/confidentiality guards, quarantine, MVC-0/1/2
assembly and prospective resolver snapshots (E003, E249–E294). Raw fetching/parsing lives in `ingest/`
(`fforest-ingest`, `fforest-geo`, INV-P7); S0 DTOs live in `fforest-core::data_contract` (§33.4, INV-SUB-1) so
main reads compiled corpora without `fsqlite =0.5.1`. Serves four decisions: (1) **SEED** — `Analog-SabinePine-01`
and FS-1/2 without coordinates, PII or real identities; (2) **CAL/VAL** — MVC-0/1 corpora for remeasurement and
calibration; (3) **DRV/VAL** — hashed first-publication snapshots (§33.9, INV-P4); (4) **Boundary control** —
ADR-DATA-01/-05/-06/-10 before staging/export.

**2025–2026 base rates (FACT):** USDA's 2026-03-31 USFS restructuring exposes ~1/3 of FIA staff across ~57/77
facilities (E269; IDS/VIIRS/NHD/GHGRP losses in App. E); free data caps at L3 (§33.8 Paywall Proxy table).

### 33.2 Verdicts on method

App. A.2/B (`H-B5-A/E`, `H-B1-F`, `IW-08/22`, X4) are carried in §33.3 *Rejected* clauses.

### 33.3 Decisions

- **ADR-DATA-01 — Four-tier licence firewall at ingest and export (DESIGN; E276–E283, R6 §4).** Every source enters
  through one `LicenceTier`: `T1PublicDomain`, `T2OpenAttribution`, `T3IsolatedOrFactsOnly`, or `T4Banned`. T4 is
  refused at constructor time in the `PublicCore` product (FFOREST-REF-251); T2 exports carry a machine-generated
  FMT-NOTICE-1 bundle; T3 copyleft software and copyrighted documents stay behind subprocess or facts-only
  boundaries and are never linked or redistributed raw; derived artifacts carry per-source `SourceObligation`s under
  joins (IW-22; EC-17). T4 is a product-policy exclusion from the public reproducible core, not a finding that every
  use is unlawful (EC-16): a `TenantOverlay` may use a source the tenant licenses, for exactly its entitled uses
  (274). The terms snapshot (`terms_sha256`) and the policy row are separate versioned records; the statutory FIA/TPO
  wall (F.3, 252) is unchanged. *Why:* the free-data universe mixes federal public domain, attribution licences,
  copyrighted state PDFs, and paid series republished by extension offices (E276–E283); one tainted row (e.g.,
  licensed TMS prices inside MS State or UADA reports, E281) makes every derived world unshippable, so taint must be
  a boundary type rather than a review step, and a per-source union (not a max or a tier set) preserves every notice
  and boundary. Licences differ: Earth Engine supports registered commercial projects, ODbL separates derived
  databases from produced works, and facts are not copyrightable though contracts can bind (review EC-16, S6/S9/S10,
  2026-11-28). *Rejected:* scraping paid-proxy extension PDFs (TMS taint E281), OSM ODbL roads in the public database
  (share-alike, E280) or Earth Engine use without a commercial project (ToS, E280); "paid means prohibited" (bars
  lawful tenant use); a binary public/private split (cannot express facts-only or subprocess-only isolation);
  inferring T1 from a `.gov` hostname (ignores third-party rights on agency pages, E279).
- **ADR-DATA-02 — TTPT + TX FIA as sole primary Southern anchor; LDAF as VAL-only (DESIGN; ADJ X4 #1, C100, E289).**
  East Texas Timber Price Trends (TTPT, bimonthly, `$/ton`) and Texas FIADB remeasured plots anchor the M0–M1 Southern
  wedge (`Analog-SabinePine-01`); Louisiana LDAF quarterly reports (`$/MBF Doyle`, `$/standard cord`) enter strictly as
  a VAL/plausibility stream with suppressed cells kept `KnowledgeState::Redacted`, native units unconverted (E234), and
  `OutcomeVintageRule` bound up front. *Why:* TTPT has a verified 46–72 d publication lag (median 50 d, C058) and
  matches the wedge's `$/ton` basis, whereas LDAF suppressed 40% (6/15) and 53% (8/15) of pine cells in Q1/Q2-2026 and
  retroactively revised Q1 pine sawtimber by −28% (C100, App. E.4), so co-anchoring on LDAF would inject missingness,
  revision drift, and a Doyle-to-ton conversion assumption into the wedge. *Rejected:* LDAF as co-equal Southern
  anchor (it would inject that missingness and drift; DOWNGRADE, X4 §3.2); public REIT 10-K/10-Q filings as
  primary calibration corpus (KILL as primary, H-B5-A: regional granularity, PU coverage 0/5; retained only as M2+
  `REIT-MACRO-CHECK` in MVC-1).
- **ADR-DATA-03 — Per-domain calibration with release-epoch clustering (DESIGN; ADJ X4 #2, C052, C057, C059, C062,
  C066).** Scores are reported strictly per `(region, estimand, lane, baseline, window)` with release epochs as
  clusters; powered real-world skill gates inside 24 months run only on pooled multi-state FIA remeasured plot panels
  and WA DNR/BCTS public auctions, with eligibility and power thresholds owned by P2 §10. *Why:* Southern stumpage
  yields 10–11 TTPT periods in 24 months (`n_eff ≈ 12–50`, C059), which cannot power `δ < 0.35` fixed-n (P2 §10.5,
  PM-6), and pooling `≈ 290/yr` PNW/BC auctions into a Southern claim launders PNW bidding data into Southern prices
  (X4 §3.1); release-epoch clustering counts truly independent units. *Rejected:* dual-clock pooled PNW + South
  `n_eff ≥ 35` claim inside 12–18 months (KILL as pooled claim, H-B5-E: Southern epochs reach only 6–8 at M12, C100);
  unclustered fixed-n tests (overstate power under statewide shocks, C057).
- **ADR-DATA-04 — M0 Week-1 mirroring and pinned first-publication snapshots (DESIGN; E269–E275, C055–C056, C100).**
  The at-risk series of §33.8 are mirrored locally in M0 Week 1 with `content_sha256`, `terms_sha256`, canonical URL,
  and `RecordTime`; every M0–M4 forecast lane resolves against a hashed first-publication snapshot and logs later
  revisions separately (FFOREST-REF-270). *Why:* federal data infrastructure is eroding now (§33.1), and both FIADB
  (`GA_POP_EVAL` `MODIFIED_DATE` batches, C055) and Southern price series (TTPT fn. 4, LDAF −28%, C056, C100) revise
  published values, so resolving against a live URL would score forecasts against numbers that did not exist at
  registration (INV-P4). *Rejected:* unversioned live federal URLs in the gym loop (links vanish or silently revise;
  KILL, C056, E269, E275); final-revision resolution everywhere (moves targets after registration; permitted only per
  lane via `FinalRevisionAtHorizon` citing a publisher policy, §33.4).
- **ADR-DATA-05 — Statutory confidentiality and the de-fuzzing ban (DESIGN; E253, E278, E282, E293–E294).**
  `fforest-ingest` prohibits joins matching perturbed FIA coordinates to 3DEP lidar, NAIP, or parcel geometry
  (FFOREST-REF-252); `PLT_CN`-to-TreeMap joins stay internal to `ingest/`; exported worlds emit synthetic stands under
  `Analog-*` aliases with parcel owner PII stripped pre-staging (FFOREST-REF-265) and zero synthetic attribution to
  real companies or real Indigenous Nations (FFOREST-REF-266, E284). *Why:* 7 U.S.C. § 2276(a)(1)–(2) bar
  non-statistical use and disclosure, (d)(10) brings FIA (16 U.S.C. § 1642(e)) into scope (E293; App. F.3), and
  public FIA coordinates are perturbed 0.5–1 mi with ~20% private plots swapped (E253) specifically to prevent
  re-identification. *Rejected:*
  "plot finder" joins to sharpen calibration (the statutory breach itself); exact FIA coordinates by agreement (outside
  M0–M4; OPEN-DATA-8 decides private MVC-2).
- **ADR-DATA-06 — Absence is not zero and evidence is typed per product (DESIGN; E021, E255, E257, E270–E271;
  review EC-12).** Every `DataSourceRecord` lists `ProductRecord`s that give each product's fields an
  `EvidenceMethod`, error model and calibration lineage. Model-based, imputed and simulated products (TreeMap,
  BIGMAP, NIDRM, FSim, NTEMS, VDYP, NSVB biomass, GEDI L4A/L4B) never satisfy `Measured` claims (FFOREST-REF-256);
  products sharing a lineage id never count as independent confirmation (FFOREST-REF-273); coverage holes emit
  `KnowledgeState::NotObservable` with coverage masks, never 0 (FFOREST-REF-254). *Why:* coverage holes are large
  and expanding (2025 IDS `< 25%` CA and stopped in the East, E270; GEDI stops at `51.6°N`, E271; sparse SSURGO
  `forprod`, E257), and coercing gaps to zero or treating imputed pixels as measurements silently corrupts
  downstream fits. One source mixes raw, retrieved and modelled products: review EC-12 (2026-11-28) cites
  ORNL DAAC's GEDI L4A biomass *predictions* with prediction SE beside L2A retrieved heights, which a source-wide
  Boolean marked "Yes". *Rejected:* zero-filling unflown extents (biases hazard to zero); single TreeMap pixels as
  stand observations (FFOREST-REF-255); a per-source `is_observation` flag (one error mechanism per source).
- **ADR-DATA-07 — Oracle-lane Landbase by Month 3; `fforest-geo` off the M0 gate (DESIGN; ADJ X4 #7 as amended by lead ruling E5, ADJ X2, C097).**
  First MVC-0 Landbases compile through an isolated external GIS lane (T3, marked `Transferred`, never gate-eligible
  for area certification, FFOREST-REF-259; subprocess failure refuses via FFOREST-REF-553) by Month 3, staged to
  `staging/` for mirror promotion (§30.5). MVC-0 includes 3DEP 30 m/10 m DEM terrain (P3A §13 step 6); `fforest-geo`
  matures in `ingest/` and 3DEP lidar / 1 m DEM / CHM defer to MVC-1 (M2), with MVC-0 using a synthetic cruise obs
  model. *Why:* the M0–M1 wedge holds 20–30 strata × 3–5 mills (`≤ 25` haul cells), while CHM requires LAS/LAZ tooling
  (PM-3), so putting pure-Rust raster readers on M0 would stall the kernel loop on GIS plumbing. *Rejected:* pure-Rust
  `fforest-geo` + 3DEP CHM/lidar on the M0 critical path (DOWNGRADE, H-B1-F, X4 §3.5); external pure-Rust geo crates
  as main dependencies (H-B1-D, KILL narrowed).
- **ADR-DATA-08 — FVS is an offline Oracle; the Rust lift is the truth member (DESIGN; C009–C010, ADJ X7 #5/#9, P3A
  ADR-GROW-11).** FVS (US public domain, tag `2027.1.1` / `5315d09e`, App. E.6/F.1) runs strictly as a pinned Linux
  subprocess Oracle outside every Cargo graph for fixtures and parity (P3A GATE-GROW-ORACLE-01; subprocess failure
  refuses via FFOREST-REF-553); the truth-member rule is P3A ADR-GROW-11's. The data lane supplies pinned FVS
  inputs/outputs and owns no growth gate. *Why:* FVS is offline-only and too slow for the gym inner loop (X4 §3.6),
  while the Rust lift is action-responsive and deterministic under INV-P5. *Rejected:* calling FVS-SN directly in the
  gym hot loop (too slow, KILL, X4 §3.6); promoting a surrogate as primary truth member (it adds fit error the
  parity-tested lift lacks; only via KILL-GROW-LIFT).
- **ADR-DATA-09 — Quarantine on import and a dialect registry (DESIGN; B7 §6.7, INV-P2; absorbs retired P3C
  ADR-FIELD-01).** All inbound public and field files pass `ImportQuarantineRegion` using bounded pure-Rust
  parsers, a `registries/dialects.toml` row (FMT-DIALECT-1, §33.4), `Untrusted<String>`, and zero-drop
  `QuarantineReport` (260, 261). *Why:* external CSVs, PDFs and vendor exports are the cheapest prompt-injection
  vector and change column meaning and units without notice (B7 §6.7); a pinned dialect keeps unknown columns out
  of calculations until a reviewed row binds their measurand and makes every parse reproducible. *Rejected:*
  header-based schema/unit inference (guesses bases); per-vendor parsers outside the registry (silently admit
  schema drift); row-skipping parsers (silent drops).
- **ADR-DATA-10 — Zero silent stand-ins and strict synthetic partition (DESIGN; E066).** Missing registered files
  refuse with FFOREST-REF-267 (exit 8) and digest mismatches refuse with P2 FFOREST-REF-218 (exit 8), naming every
  affected path; every synthetic fixture carries an unremovable `synthetic: true` bit disqualified from real-data
  gates (FFOREST-REF-259). *Why:* `franken_mining` suffered silent stand-in fallbacks (E066) whose synthetic numbers
  became indistinguishable from real evidence once folded into scores. *Rejected:* silent fallback to synthetic
  defaults (false proof); removable or optional synthetic flags (easy laundering).

### 33.4 Types and interfaces

S0 data-contract types hold no `fsqlite` or `asupersync` type (INV-P7, B1 P-4); crate homes are §33.1's.

```rust
// DESIGN — persisted S0 types in fforest-core::data_contract (FMT-DATASRC-1, FMT-CORPUS-1)
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LicenceTier {
    T1PublicDomain, // U.S. federal 17 U.S.C. § 105 or CC0
    T2OpenAttribution { licence_id: String, required_notice: String, change_note_required: bool }, // CC BY 4.0/OGL/Copernicus
    T3IsolatedOrFactsOnly { boundary: IsolationBoundary, max_verbatim_bytes: usize }, // GPL subprocess/PDFs/filings/parcels
    T4Banned { reason: BanReason }, // permanently banned (FFOREST-REF-251)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LicenceTierKey { T1, T2, T3, T4 } // LicenceTier without payload; Ord, so LicenceSet is a BTreeSet

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeEntry { pub source_id: String, pub licence_id: String, pub text: String, pub change_note: Option<String> }
pub struct NoticeBundle { pub entries: Vec<NoticeLine>, pub notice_txt: Sha256 } // FMT-NOTICE-1 JSON map, NOTICE.txt
pub struct NoticeLine { pub entry: NoticeEntry, pub licence_url: String, pub terms_sha256: Sha256 } // sorted, unique

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AllowedUse { Ingest, Fit, Derive, PublicRelease, RawRedistribute }
pub enum ProductPolicy { PublicCore, TenantOverlay { tenant: String } } // project policy, not a legal finding
pub struct Entitlement { pub tenant: String, pub contract_sha256: Sha256, pub from: CivilDate,
    pub until: Option<CivilDate>, pub uses: BTreeSet<AllowedUse> } // licence a tenant holds; expired grants nothing: valid on
    // day d iff from ≤ d ≤ until (inclusive; d = UTC civil date of as_of), checked at admission and each export (274)
pub struct SourceObligation { pub terms_sha256: Sha256, pub terms_version: String, pub tier: LicenceTierKey,
    pub uses: BTreeSet<AllowedUse>, pub isolation: Option<(IsolationBoundary, usize)>, // T3 boundary, max bytes
    pub notice: Option<NoticeEntry>, pub entitlement: Option<Digest32>, pub lineage: Vec<String> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicenceSet { pub tiers: BTreeSet<LicenceTierKey>, // display summary only, never export proof
    pub sources: BTreeMap<String, SourceObligation> } // join: union by source id; equal obligations merge (uses intersected, lineage unioned), unequal ones refuse 276
pub enum LicenceJoinError { ConflictingObligation { source_id: String } } // B3D-WP-01a-04; surfaced as 276

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsolationBoundary { SubprocessOnly, FactsOnlyNoRawExport, OracleLaneTransferred }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BanReason {
    PaidProprietarySeries,     // TMS, Forest2Market, Random Lengths, Forisk, RISI, NCREIF, Regrid, PTAEDA4
    TmsRepublishedExtension,   // MS State, UADA reports containing licensed TMS rows (E281)
    ExchangeMarketDataNoLic,   // CME delayed/historical quotes (E281)
    ShareAlikeDatabaseTaint,   // OSM ODbL inside published road network (E280)
    NonCommercialPlatformTos,  // Earth Engine use without a registered commercial project and dataset terms (E280)
    RestrictedProvincialLicence, // SK SFVI: provincial inventory under terms barring redistribution (F.2)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutcomeVintageRule {
    FirstPublicationHashed,                // Default for all M0–M4 lanes: resolves on first hashed snapshot (C056, C100)
    FinalRevisionAtHorizon { lag_days: u32 }, // Only on a resolvers.toml row citing the publisher's revision policy
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MvcTier { Mvc0Wedge, Mvc1DualRegion, Mvc2PrivateMetrology }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cadence { Monthly, Bimonthly, Quarterly, Annual }

// RecordTime owned by P2 §8.5; ledger RecordRef is separate
pub struct EcoUnitCode(pub String); // USFS ECOMAP07 MAP_UNIT_SYMBOL (e.g. "231Ea"); consumed by §13.4/BD-126
pub enum EvidenceMethod { DirectMeasurement, SensorRetrieval, DesignBasedEstimate, ModelBasedEstimate, Imputation,
    AdministrativeReport, Simulation }
pub struct NativeSupport { pub cell_m: f64, pub positional_rmse_m: Option<f64> } // FS-02: as published
pub struct ProductRecord { pub product_id: String, pub fields: Vec<String>, pub method: EvidenceMethod,
    pub error_model: Option<Digest32>, // instrument, retrieval or model error and covariance card
    pub lineage: BTreeSet<String>,     // calibration/training source ids; shared ids are one line of evidence
    pub native: Option<NativeSupport> }
#[derive(Clone, Debug)]
pub struct DataSourceRecord { // external bytes use P2 §8.4 Sha256; internal CAS roots use Digest32
    pub source_id: String, // <publisher>.<series>[.<region>].<vintage>; --source takes unversioned key ("ldaf.quarterly")
    pub canonical_url: String, pub retrieved: RecordTime, pub content_sha256: Sha256, // mismatch → 218
    pub terms_url: String, pub terms_sha256: Sha256, pub vintage_tag: String, pub products: Vec<ProductRecord>,
    pub coverage_mask_ref: Option<Digest32>, // FMT-COVMASK-1 CAS root; mandatory for IDS/GEDI/SSURGO/NAIP
    pub licence: LicenceTier, pub confidentiality: Label /* P4 §28.11 */, pub mvc_tier: MvcTier, pub dialect_id: String,
}
// registries/sources.toml `[[source]]` row (FMT-DATASRC-1, BD-090); a DataSourceRecord's source_id is `<key>.<vintage>`
pub struct SourceRow { pub key: String, // unversioned `<publisher>.<series>[.<region>]`, e.g. "ldaf.quarterly"
    pub publisher: String, pub canonical_url: String, pub terms_url: String, pub licence: LicenceTier,
    pub confidentiality: Label /* statutory markers, P4 §28.11 */, pub products: Vec<ProductRecord>,
    pub mvc_tier: Option<MvcTier>, pub dialect_id: Option<String>,
    pub proxy_for: Vec<String> /* paid source keys it stands in for */, pub gotchas: Vec<String> }
#[derive(Clone, Debug)]
pub struct MirrorReceipt { // FMT-DATASRC-1; fforest-mirror role
    pub source_id: String, pub tool: String /* FF-ORA */, pub argv: Vec<String>, pub http_status: u16,
    pub headers_sha256: Sha256, pub body_bytes: u64, pub content_sha256: Sha256, pub terms_sha256: Sha256,
    pub members: Vec<(String, Sha256)>, pub retrieved: RecordTime,
}
// FMT-COVMASK-1 (S0 fforest-core::data_contract): where a product observed; outside, cells are NotObservable
pub struct CoverageMask { pub source_id: String, pub product_id: Option<String>, pub crs: String, // EPSG code
    pub covered: Vec<String> } // sorted unique WKT POLYGON/MULTIPOLYGON in `crs`; P-8 JSON in FMT-CAS-1

// FMT-RESOLVER-1: one [[resolver]] row of registries/resolvers.toml (§33.7)
#[derive(Clone, Debug)]
pub struct ResolverSourceSpec {            // Data side of a P2 §10.4 lane; P2 owns baselines, power & eligibility
    pub stream_id: String,                 // "tx.ttpt.pine_saw" | "ga.fia.plot_grm" | "wa.dnr.auction"
    pub source_key: String,                // unversioned registries/sources.toml key (SourceRow.key)
    pub region_domain: String,             // Per-domain reporting key; cross-domain pooling banned
    pub cluster_unit: String,              // "release_epoch" | "county_panel" | "business_area_quarter"
    pub unit_basis: String,                // Explicit Qty basis (e.g. "USD/green_short_ton", "USD/MBF_Doyle")
    pub outcome_vintage_rule: OutcomeVintageRule,
    pub expected_lag_days: (u32, u32),     // Verified min/max lag window (C052, C058, C060)
    pub cadence: Cadence,
    pub prior_rho: Option<(f64, f64)>,     // ICC range, ASSUMED until P2 §10 measures ρ̂
}

pub struct DataLaneProvenance { // FMT-ENV-1 keys in this order
    pub synthetic: bool, pub mvc_tier: Option<MvcTier>, pub license_ceiling: Option<LicenceTierKey>,
    pub confidentiality_join: Label, pub notice_digest: Option<Sha256> /* SHA-256 of the P-8 NoticeBundle JSON */, pub coverage_gaps: Vec<Digest32>,
}
pub struct TerrainThresholds { pub region: String, pub edition: String, pub max_slope_permille: [u16; 3] }
pub struct ValidationCorpusManifest { // FMT-CORPUS-1; S0
    pub corpus_id: String /* label `<tier>-<YYYY-MM-DD>` (UTC date of the latest source `retrieved.hi`); `--corpus <id>` takes the manifest's FMT-CAS-1 root */, pub tier: MvcTier, pub synthetic: bool, pub sources: Vec<DataSourceRecord>,
    pub licences: LicenceSet, pub notice_bundle_sha256: Option<Sha256>, // SHA-256 of the P-8 NoticeBundle JSON (pins notice_txt)
    pub compiled_landbase_digests: Vec<Digest32>, pub analog_mill_universe: Option<Digest32>,
    pub terrain_thresholds: Option<TerrainThresholds>, // FS-2; strictly ascending ground < steep < cable (else 218)
    pub pair_corpora: Vec<Digest32>, // FMT-FIAPAIR-1/FMT-BCCORPUS-1 roots, under the same licence join
}
// Ingest only (fforest-ingest::quarantine)
pub struct ImportQuarantineRegion { pub max_bytes: u64, pub max_rows: u64, pub dialect_id: String,
    pub strip_pii_columns: Vec<String> } // runs bounded pure-Rust parser + residual scan → QuarantineReport
// S0 fforest-core::data_contract: quarantine output, read by main (FMT-DATASRC-1, INV-SUB-1)
pub struct QuarantineReport {
    pub source_id: String, pub dialect_id: String, pub vendor: String, pub version: String, // bound dialect row
    pub input_sha256: Sha256, pub max_bytes: u64, pub max_rows: u64, // input revision and region caps
    pub rows_read: u64, pub rows_emitted: u64,
    pub rows_redacted: u64, pub rows_not_observable: u64, pub rows_dropped: u64, pub notices: Vec<NoticeEntry>,
    pub pii_tokens_detected: u64, pub cas_digest: Digest32, pub stderr_digest: Option<Digest32>,
    pub transferred: bool, // rows read from the BD-905 sqlite3 fallback export (P5A §30.11)
}
pub enum RowState { Emitted, Redacted, NotObservable } // record partition; K0 maps it to §7.4 KnowledgeState
pub enum EmittedCell { Qty(Option<ExactQty>) /* None: a token cell */, Id(String), Time(String),
    Text(Untrusted<String>), Real(u64) /* sqlite-literal REAL: IEEE-754 bits */, Bytes(Vec<u8>) /* BLOB */ } // one per dialect column in row order; `pii` columns are never emitted
pub struct EmittedRow { pub row: u64 /* source record number */, pub state: RowState, pub cells: Vec<EmittedCell> }
// S0 fforest-core::data_contract: the one P-8 line the `fforest-ingest` bin prints (§33.7, INV-SUB-1)
pub struct IngestLeafResult { pub leaf: String, pub staged: Vec<(String, Digest32)>, // (FMT id, root)
    pub refusal: Option<Refusal> }
// S0 fforest-core::data_contract (FMT-DATASRC-1): written last in each exchange/<format-id>/<digest>/ entry by
// `data exchange promote` (P5A §30.5, BD-117) and returned verbatim on an exact retry
pub struct PromoteReceipt { pub format_id: String, pub digest: Digest32 /* the entry's root */,
    pub staged_path: String, pub promoted_path: String,
    pub checks: Vec<String> /* passed G-XCHG checks in order: regular_file, digest, listed_format, ancestry,
                               terms, authority, scan, parse */ }
```

**Persisted format registry (DESIGN):** FMT-DATASRC-1 (`DataSourceRecord` + `MirrorReceipt` JSON/TOML, and the
quarantine output: `QuarantineReport` + `EmittedRow`s, and the `fforest-ingest` result line `IngestLeafResult`), FMT-CORPUS-1 (`ValidationCorpusManifest` with `synthetic`
bit, `notice_bundle_sha256` and `pair_corpora`), FMT-NOTICE-1 (machine-generated
per-export `NOTICE.txt` + JSON attribution map), FMT-DIALECT-1 (`registries/dialects.toml` column-to-`Qty` contract),
FMT-MILLEVT-1 (`registries/mill_events.toml`, §33.8), and FMT-MILLU-1 (`AnalogMillUniverse` crossing, §33.8).

FMT-DIALECT-1 rows (typed below) bind before parse (FFOREST-REF-260). Partition logically parsed input records
once into emitted, redacted or not observable; malformed records retain their position and refuse 261 before
publication. A `qty` cell holding a `suppressed` token is Redacted and one holding an `absence` token is
NotObservable; a record with any Redacted cell is redacted, else with any NotObservable cell not observable,
else emitted. A row whose two lists share a token is invalid (260). Quarantine classifies each cell once;
G-DATA-ABS checks the states and masks it emits and never re-decides a cell. `QuarantineReport.cas_digest`
roots one P-8 array of the `EmittedRow`s in source order; report and rows are the FMT-DATASRC-1 quarantine
output (INV-SUB-1) for corpus tables and §28.12 uploads alike. PDF/GIS oracle outputs keep original and
conversion digests. FMT-NOTICE-1 (`NoticeBundle`) sorts
by (source_id, licence_id, text, change_note) and deduplicates identical entries. NOTICE.txt has one block per
NoticeLine: `Source: <source_id>`, `Licence: <licence_id> <licence_url>`, `Terms-SHA256: <hex>`, the text, then
`Changes: <change_note>` when present, each LF-ended, one empty line between blocks and one final LF; the JSON
map is the P-8 `NoticeBundle`; UTF-8 LF and canonical JSON map
carry source, attribution, licence URL, terms digest and change note. Missing mandatory facts-only bounds hold
raw export (264). `LicenceSet.sources` persists every input's terms, uses, T3 boundary and bound, notice and
lineage (EC-17); export eligibility is computed from those obligations, never from `tiers`. Fixture
`licence_join_t2_t3x2`: one T2 source and two T3 sources (`SubprocessOnly`, `FactsOnlyNoRawExport`) keep the
notice and both boundaries through join, canonical serialization, cache reload and detached export verification;
a dropped obligation changes the digest and its raw export refuses 264.

```toml
# registries/dialects.toml (FMT-DIALECT-1), §30.6 TOML; a new vendor version is a new row
[[dialect]]
dialect_id = "…"                # string, unique; DataSourceRecord.dialect_id and `--dialect` cite it
source_id = "…"                 # string: unversioned registries/sources.toml key, or a §24 tenant feed
vendor = "…"                    # string: producing system or publisher
version = "…"                   # string: vendor format version; an unlisted version quarantines (ADR-DATA-09)
container = "csv"               # csv | pdf | gpkg | shp | las | cog
cells = "plain"                 # plain | sqlite-literal (P5A §30.11; REAL → Real bits, BLOB → Bytes, NULL via `absence`)
vintage = "…"                   # string: the publisher vintage label this dialect parses
crs = "EPSG:26915"              # optional string: EPSG code; required for gpkg, shp, las and cog
time_zone = "America/Chicago"   # optional string: IANA zone; required when a column holds local time
absence = ["NA", "-"]           # [string]: tokens read as NotObservable (§7), never as zero
suppressed = ["*"]              # [string]: publisher suppression tokens read as Redacted (§7), never as zero
max_bytes = 1073741824          # u64: ImportQuarantineRegion byte cap per input (an example value)
max_rows = 10000000             # u64: record cap per input; over either cap refuses 261 before staging
[[dialect.column]]
source = "…"                    # string: exact source header or field name
role = "qty"                    # qty | id | time | text (Untrusted<String>) | bytes (BLOB) | pii (stripped before emit)
kind = "Price"                  # qty only: QuantityKind tag (§8)
method = "…"                    # qty only: string MethodEditionId (§8)
unit = 12                       # qty only: u32 MeasUnit, a registries/units.toml [[unit]] id
bases = ["Green"]               # qty only: [string] BasisTag spellings (§8)
support = "County"              # qty only: variant tag of the §9.4 spatial support enum
```

### 33.5 Invariants and guards

- **INV-DATA-1.** Derived artifacts inherit the join of input `LicenceSet`s (obligations unioned by source,
  allowed uses intersected) and `Label` (P4 §28.11); `T4Banned` is absorbing for `PublicCore` (G-DATA-LIC). A
  `TenantOverlay` admits a T4 or T3 source only for the `AllowedUse`s of a valid tenant `Entitlement`, in tenant
  storage with private model artifacts; absent or expired entitlement, a use outside it, or overlay bytes in a
  public build refuse 274. Fixture `entitlement_states`: one paid source with no licence, a valid tenant licence, a
  public redistributable licence (T2) and an expired entitlement gives 251, overlay fit only, public release, 274.
- **INV-DATA-2.** Reject any recovery join from FIA plot ids/perturbed positions to fine external locations
  (252); enforce P2 120 separately for general resolution. Every protected source has restricted raw custody.
  Strip dialect-tagged identifier, owner and location fields before staging. Scan normalized emitted text and
  aliases against the private dictionary of exact multiword names and registered ids, plus standalone
  address/coordinate fields; preserve only hit counts and redacted row ids. Uncertain matches hold staging.
  The dictionary stays in `custody/` and only `fforest-mirror` scans with it: when quarantining a custody input
  before staging, and in `data exchange promote` before install. The scan applies NFKC and case-folding, collapses
  each run of non-alphanumeric characters to one space, and matches whole-token runs: equal to an entry is a hit,
  equal to a run of two or more tokens inside a longer entry is uncertain. Agent-run checks read only hit counts
  and redacted row ids.
  Parcel residue → 265, real-entity disclosure → 266; neither envelope includes protected tokens.
- **INV-DATA-3.** Every T2 export carries FMT-NOTICE-1; every mirror entry records `content_sha256` and `terms_sha256`
  (G-DATA-LIC).
- **INV-DATA-4.** Missing coverage and suppressed cells stay `NotObservable`/`Redacted` with masks (G-DATA-ABS).
  Only `DirectMeasurement` or `AdministrativeReport` of the claimed measurand itself (a reported price or receipt),
  its registered `DesignBasedEstimate` (one EVALID), or `SensorRetrieval` of the retrieved quantity itself
  satisfies `Measured`; products whose `lineage` intersects
  count once (G-DATA-OBS). Fixture `obs_method_split`: GEDI L2A RH98 admits as a canopy-height retrieval; L4A AGBD
  or an NSVB biomass field offered as `Measured` biomass returns 256; L4A and L4B counted as two confirmations
  return 273 (L4B grids L4A footprints), while FIA DBH passes as `DirectMeasurement`.
- **INV-DATA-5.** FIADB queries pin one `EVALID`; resolutions bind `OutcomeVintageRule` to a hashed snapshot
  (G-DATA-VINT).
- **INV-DATA-6.** Zero silent stand-ins (FFOREST-REF-267 / P2 FFOREST-REF-218); `synthetic == true` manifests fail
  real-data gates (G-DATA-SYNTH).
- **INV-DATA-7 (Selection-sealed holdouts, INV-P1).** The *selection* of held-out units, generator seeds, and
  confirmation-world parameters derived from public corpora reside under `fforest-sealer`, whereas underlying public
  values are integrity-pinned, not secret. A public-data gate is therefore valid only when prospective
  (register-before-resolve, P2 §10) or scoring sealed generator worlds with held-out lineage (P3C §21.3
  ADR-RISK-01). Network egress for confirmation sessions is OPEN-DATA-9.
- **INV-DATA-8.** `QuarantineReport.rows_dropped == 0` with
  `rows_read == rows_emitted + rows_redacted + rows_not_observable + rows_dropped`, dialects registered, free text in
  `Untrusted<String>` (G-DATA-QUAR, INV-AUTH-8).
- **INV-DATA-9 (Non-agent mirror writers, INV-P4).** `mirror/`, `exchange/`, and resolver snapshots are written only by
  the `fforest-mirror` role: the non-agent OS account `fforest-mirror`, run by a human or a human-scheduled job. A
  caller holds the role only when its effective uid is that account's uid; no flag or environment variable asserts
  it, and the CLI and the `fforest-ingest` child each check it before any I/O (330, zero staged bytes). Agents stage compiled artifacts under `staging/` and
  have read-only access to `mirror/` and `exchange/`, so agents can never write what main trusts or outcomes they are
  scored against (P2 §10.6, P5A §30.5).
  Protected raw bytes (T3, and statutorily confidential bytes such as TPO, PII and parcel-owner fields) live only
  in `custody/`, owned by `fforest-mirror` with mode 0700 and unreadable by agent accounts (INV-DATA-2); `mirror/`
  CAS holds T1/T2 payloads and, for a protected object, only its MirrorReceipt and a custody locator. A
  quarantine or verification that reads custody bytes runs as `fforest-mirror` (330 otherwise) and stages only
  G-DATA-CONF-clean outputs; an agent's `data verify` checks that role's receipt for protected objects.

Each guard blocks the §33.6 triggers of its codes (exits there): G-DATA-LIC 251, 253, 264; G-DATA-CONF 252, 265,
266, and a missing OCAP token is P3C FFOREST-REF-410 (exit 7); G-DATA-ABS 254; G-DATA-OBS 255, 256, 273;
G-DATA-VINT 257, 258, 270, and mixed NSVB editions are P2 113; G-DATA-SYNTH 259; G-DATA-QUAR FFOREST-REF-260, 261,
and basis pooling is P2 105/106. Fixture `quarantine_one_each` has one emitted row, one Redacted row (LDAF `*` in
`suppressed`) and one NotObservable row (`NA` in `absence`); planted loss returns 261.

### 33.6 Refusals

Data-lane sub-block 250–299 plus 553 (spine §S10; retired 551/552/554/263 mapped in PART-REGISTERS; unit/log-rule
pooling is P2 105/106; digest mismatch is P2 218; lane power is P2 226). Every `fix_cmd` below is executable by the
receiving role; where an `admin` or `owner` action is needed, `fix_hint` states `requires_input` naming that role.

| Code | Name | Exit | Trigger | `fix_cmd` (caller-eligible) / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-251 | `BannedSourceT4` | 7 | `T4Banned` paid, TMS-republished, ODbL, uncommercial Earth Engine, or SK SFVI source in a `PublicCore` build. | `fforest data catalog --proxy-for <source>` / use T1–T3 proxy |
| FFOREST-REF-252 | `StatutoryConfidentialityJoin` | 7 | FIA de-fuzz (`PLT_CN` to 3DEP/NAIP/parcel/pixel), TPO mill inversion, or NWOS microdata (7 U.S.C. § 2276). Non-recovery sub-radius joins are P2 120. | null / aggregate to analog stand or county; drop `PLT_CN` join |
| FFOREST-REF-253 | MissingAttributionOrTermsHash | 7 | Missing terms digest or missing/stale verified T2 NOTICE for export. | `fforest data notice --corpus <id>` / retain terms snapshot |
| FFOREST-REF-254 | `AbsenceCoercedToZero` | 3 | Unflown IDS extent, GEDI `> 51.6°N`, missing SSURGO `forprod`, or LDAF `*` coerced to 0. | `fforest data corpus audit --manifest <p> --check-gaps` / emit `NotObservable`/`Redacted` with mask |
| FFOREST-REF-255 | `SinglePixelImputationClaim` | 3 | TreeMap 30 m single pixel treated as observed stand truth (E255). | null / aggregate imputed plots over stand polygon, tag `Modelled` |
| FFOREST-REF-256 | `ModelPriorAsObservation` | 3 | A product whose `EvidenceMethod` is not `DirectMeasurement` or `AdministrativeReport` of the measurand, its registered `DesignBasedEstimate`, or `SensorRetrieval` of the retrieved quantity (TreeMap, FSim, NIDRM, VDYP, NTEMS, NSVB biomass, GEDI L4A/L4B) promoted to `Measured`. | `fforest data catalog --role observation` / re-bind to observation source |
| FFOREST-REF-257 | `FiaEvalidAggregationError` | 3 | FIADB query omits `EVALID` or sums tree rows across `EVALID`s (E254). | `fforest data corpus audit --manifest <p> --check-evalid` / pin one `EVALID` |
| FFOREST-REF-258 | `SnapshotUnpinned` | 6 | Resolution or `FiaPairCorpus` lacks pinned `snapshot_sha256`, or incompatible volume/biomass edition join on `FiaPairCorpus`/GRM parity (absorbs P2 227, P3A 713; §14.1); or an admitted source's `vintage_tag` differs from its Week-1 manifest `release`. | `fforest data resolver list --domain <r>` / `requires_input`: `fforest-mirror` runs `data resolver snapshot --stream <id>` or pins the state FIADB Week-1 `release` (the admitted `vintage_tag`) and the FIADB dialect row's volume `method` |
| FFOREST-REF-259 | `SyntheticFixtureInRealGate` | 8 | `synthetic: true` corpus or `Transferred` oracle-lane Landbase passed to real-data or certification gate. | `fforest data verify --corpus <id>` / pass certified non-synthetic MVC-0/1/2 manifest |
| FFOREST-REF-260 | `UnregisteredDialect` | 3 | Inbound CSV/PDF/GeoPackage/LAS lacks a `registries/dialects.toml` row. | `fforest field dialect list` / propose dialect row (`field dialect propose`) |
| FFOREST-REF-261 | `QuarantineRowDrop` | 8 | `rows_dropped > 0` or row-conservation identity fails (`rows_read != emitted + redacted + not_observable + dropped`). | `fforest data quarantine --file <p> --dialect <id> --source <id>` / fix dialect row |
| FFOREST-REF-262 | `CrossDomainCalibrationPool` | 3 | Calibration pools distinct regions/domains (e.g., WA DNR into Southern stumpage, ADJ X4 #2). | `fforest data resolver list --domain <r>` / report per `(region_domain, estimand, lane)` (check power in P2 §10.9 `forecast lanes`) |
| FFOREST-REF-264 | `T3BoundaryBreach` | 7 | In-process GPL/TIPSY link or raw copyrighted T3 PDF/filing bytes in export. | `fforest data license-check --corpus <id>` / run out-of-process or export `Claim` facts only |
| FFOREST-REF-265 | `ParcelPiiUnstripped` | 7 | Owner name or address token survived quarantine residual scan (E282). | `fforest data quarantine --file <p> --dialect <id> --source <id>` / fix parcel strip columns |
| FFOREST-REF-266 | `RealEntityAttribution` | 7 | Synthetic artifact or `AnalogMillUniverse` names a real company or real Nation (absorbs P3C 411, E284). | null / replace with registered `Analog-*` alias |
| FFOREST-REF-267 | `MissingRegisteredArtifact` | 8 | Registered mirror file or corpus member absent from CAS (blocks silent stand-in, E066; tamper is P2 218). | `fforest data verify --corpus <id>` / `requires_input`: `fforest-mirror` runs `data mirror --source <id>` or restores CAS object |
| FFOREST-REF-268 | `ResolverEndpointUnavailable` | 5 | Scheduled public resolver fetch failed or timed out (`retryable=true`). | `fforest data resolver list --domain <r>` / log missed-release event; check KILL-DATA-01/02 |
| FFOREST-REF-269 | `RiderConditionUnmet` | 7 | §30.7 proof fails. | `requires_input`: owner supplies release proof |
| FFOREST-REF-270 | `VintageRevisionConflict` | 6 | Retroactive source revision conflicts with bound `OutcomeVintageRule` (`stale_refs`, C056). | `fforest data resolver list --domain <r>` / resolve on bound `snapshot_sha256`; log revision separately |
| FFOREST-REF-271 | `MillUniverseNotConserved` | 8 | §33.8 step 4: receipt residual, published CBP count cap, or uncovered positive mass; step 5: retained + fringe + out-of-radius ≠ frame. | `fforest data verify --corpus <id>` / repair frame or input basis; preserve the failed audit |
| FFOREST-REF-272 | `MillEventMalformed` | 8 | `registries/mill_events.toml` row has unknown key, bad date/order, invalid shifts, missing primary-doc SHA-256, or same-date conflict (§33.8 step 2). | `fforest data verify --corpus <id>` / repair FMT-MILLEVT-1 row (names line and key) |
| FFOREST-REF-273 | `NonIndependentConfirmation` | 3 | Two products whose `ProductRecord.lineage` intersects (shared calibration plots, training data or parent product) are counted as independent confirmation by a claim, gate or fit (G-DATA-OBS). | `fforest data catalog --source <id>` / count them once or cite a product with disjoint lineage |
| FFOREST-REF-274 | `EntitlementScopeViolation` | 7 | A `TenantOverlay` operation without a valid, unexpired tenant `Entitlement` covering its `AllowedUse`, or overlay bytes or derivatives in a `PublicCore` build or export (INV-DATA-1). | `fforest data license-check --corpus <id>` / record or renew the entitlement (`requires_input`: tenant), or rebuild without overlay inputs |
| FFOREST-REF-275 | `SourceRevoked` | 7 | A read, build, export or promote whose input closure holds a source id or digest tombstoned in FMT-DATATOMB-1 (KILL-DATA-03). | null / rebuild from eligible inputs without the revoked source |
| FFOREST-REF-276 | `ConflictingSourceObligation` | 7 | A `LicenceSet` join meets unequal `SourceObligation`s for one source id (terms, version, tier, isolation, notice or entitlement; `LicenceJoinError::ConflictingObligation`). | null / rebuild the older input against the current pinned terms |
| FFOREST-REF-553 | `OracleLanePreprocessorFailure` | 5 | M0–M2 external GIS oracle preprocessor, FVS-SN or pinned sqlite3 (P5A §30.11) subprocess exited non-zero, timed out or truncated output (`retryable=true`). | `fforest doctor --json` / inspect stderr digest in `QuarantineReport` & verify pinned container hash |

### 33.7 Agent surface and verbs

Data verbs emit FMT-ENV-1 (P2 §11.4). Compute provenance from admitted input ancestry: OR synthetic, highest
MVC tier present, max licence tier for display, §28.11 Label join, sorted unique authorized gap-mask digests.
Null tier and notice plus empty gaps represent no data. T2 requires a verified notice SHA-256 even in a T2+T3
join; absence returns 253 before export. A refused result exposes only metadata permitted by §28.11.
Empty data always has decision_grade=false. Fixture: T2+T3 retains both policies and the notice; withholding a
restricted mask exposes no digest; empty produces no grade. Fallbacks bind their actual provenance and ceiling.

| Verb | Milestone | Kind / Runs as | Key flags | What an agent sees / returns |
|---|---|---|---|---|
| `fforest data catalog` | M0 | `read` (agent) | `--region`, `--role`, `--tier`, `--proxy-for <paid>` | Filtered `registries/sources.toml` entries with vintage, per-product `EvidenceMethod`, lineage and native support, licence tier, paywall proxy mapping, and known gotchas. |
| `fforest data mirror` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--manifest <toml>`, `--source <id>`, `--verify-only` | Verify exact publisher identity and allowlisted redirects, then record content/terms SHA-256. SEC's declared User-Agent and aggregate ≤10 requests/s (App. E.7); redact secrets from HTTP receipt fields. |
| `fforest data verify` | M0 | `read` (agent) | `--corpus <id>` or `--manifest <toml>`, `--perturb-check` | Verifies every `content_sha256` and `terms_sha256` (with `--manifest`, each Week-1 row's receipt, and its `release` against the admitted `vintage_tag`: 258); `--perturb-check` flips one byte of a scratch copy (expects P2 218) and hides one member (expects FFOREST-REF-267). |
| `fforest data license-check` | M0 | `read` (agent) | `--corpus <id>`, `--export-path <p>` | Runs G-DATA-LIC, G-DATA-CONF, G-DATA-SYNTH, and PII/de-fuzz scans; returns pass receipt or typed FFOREST-REF-251..253, 264..266. |
| `fforest data notice` | M0 | `read` (agent) | `--corpus <id>`, `--out <dir>` | Generates deterministic FMT-NOTICE-1 attribution bundle for all T2 inputs (CC BY 4.0, OGL-*, Copernicus). |
| `fforest data quarantine` | M0 | `prepare` (agent) | `--file <p>`, `--dialect <id>`, `--source <id>`, `[--dry-run]` | Runs `ImportQuarantineRegion`, strips PII, wraps free text in `Untrusted<String>`, emits `QuarantineReport` (`rows_dropped == 0` and row-conservation identity). |
| `fforest data corpus build` | M0 | `prepare`, `async_job` (agent) | `--tier mvc0\|mvc1\|mvc2`, `--out <manifest>`, `[--wait 30\|--async]` (M1, §29.7) | Compiles pinned sources into `ValidationCorpusManifest` (FMT-CORPUS-1) and `AnalogMillUniverse` (FMT-MILLU-1) under `staging/<format-id>/<blake3>/`, listing promoted Landbase roots (compiled by `fforest-ingest landbase compile`, §13.7); main reads them only after `fforest-mirror` runs `fforest data exchange promote` (§30.5). |
| `fforest data corpus audit` | M0 | `read` (agent) | `--manifest <p>`, `--check-evalid`, `--check-gaps` | Audits FIADB `EVALID` isolation, absence masks (G-DATA-ABS), per-product `EvidenceMethod` (G-DATA-OBS), and `synthetic` bit. |
| `fforest data resolver list` | M0 | `read` (agent) | `--domain <region>` (exactly one; two or more refuse 262) | Lists `ResolverSourceSpec` rows (cadence, lag bounds, vintage rule, cluster unit, unit basis). Power, `n_req`, and eligibility live in P2 §10.9 (`forecast lanes`). |
| `fforest data resolver snapshot` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--stream <id>`, `--release <label>` | Captures publisher bytes and mirror receipts (source and terms from the row's `source_key`; release = the publisher's label); stages FMT-SNAP-1 and digest, no witness (§33.9). |

The eight ingest-backed leaves (all but `catalog` and `resolver list`, which run in main on S0 rows) run as
`fforest-ingest <leaf> <argv>` through `fforest-runtime`'s subprocess runner. The child stages outputs only as
INV-SUB-1 artifacts under `staging/<FMT id>/<blake3>/` and prints one P-8 `IngestLeafResult` line, which main keeps
in CAS, decodes with S0 codecs, rechecks by digest and wraps in FMT-ENV-1; a missing or noncanonical line refuses
218. `data exchange promote` runs one more leaf the same way before install, as `fforest-mirror`:
`fforest-ingest scan <format-id> <digest>`, INV-DATA-2's dictionary scan of the staged entry. A clean entry is
listed in `staged`; an uncertain match leaves `staged` empty with no refusal, which holds the install; a hit
returns its 265 or 266 refusal, which carries only counts and redacted row ids.
BD-108 ships both resolver leaves at M0 with the `registries/resolvers.toml` schema and launch rows. The M0
registry reader uses the core TOML subset and §28.14 role refusal from BD-040. BD-420 writes the M2 lane rows from
recorded owner values (an incomplete stream gets no row) and consumes them; BD-296 writes the M1 AL, SC and VA FIA
rows for the states it runs.
At M2 BD-431 runs `e2e/resolver_verbs.sh` under the WP-13 closer BD-439. It repeats list/snapshot and invokes
`fforest forecast register --question <q> --dist <f> --rule strict --baseline <b>` on a public lane.
Clean lineage registers; private or incomplete lineage refuses 320/7 before any forecast is appended (§28.11).
App. H.1 indexes the data registries; App. E generates from `sources.toml`. Journey D goes from mirror to
quarantine, staged corpus, verify/ licence-check, then mirror-only promotion (330 on direct agent call).
FMT-MIRROR-ID-1 (BD-098) rows are owner-set; an unset contact leaves its fetch Pending with 268.
`headers_sha256` covers the raw received headers, kept only in `custody/`; argv credentials become `<redacted>` before
hashing or recording.

```toml
# registries/mirror_identity.toml (FMT-MIRROR-ID-1, BD-098), §30.6 TOML; publisher unique
[[contact]]
publisher = "sec"               # string: the <publisher> part of registries/sources.toml source ids
user_agent = "…"                # string: declared User-Agent sent to that publisher (App. E.7)
redirect_hosts = ["…"]          # optional [string]: exact hosts a redirect may reach; else Pending/268
max_requests_per_s = 10         # optional u32: aggregate cap (unset: 1; SEC 10, App. E.7)
```

**FMT-RESOLVER-1.** One `[[resolver]]` row is one `ResolverSourceSpec` (§33.4), same keys: unique `stream_id`;
`source_key` naming a registries/sources.toml row; `outcome_vintage_rule` = `"FirstPublicationHashed"` (a FinalRevisionAtHorizon row refuses 218 until a plan edit pins its spelling and revision-policy citation) and the `cadence` enum tag; `expected_lag_days = [min, max]` (u32, min ≤ max); optional
`prior_rho` (finite ordered pair in [0,1]). Reject unknown tags and inverted bounds (218; 527 is only TOML outside the §30.6 subset). Preserve each
stream's publisher vintage; launch list and mirror staging use this wire row with no eligibility computation.

**What an agent may and may not do (INV-P1, INV-P4, INV-AUTH-9, INV-DATA-9):**

- **May:** Inspect `catalog`, `data resolver list`, `ValidationCorpusManifest`, `QuarantineReport`, and aggregated `Claim`
  outputs; propose new `dialects.toml` rows or quarantined `Assertion` parses; trigger `data verify`, `license-check`,
  and `notice` checks; request a mirror, snapshot, or `data exchange promote` run (logged for `fforest-mirror`); run
  `data corpus build` to `staging/` in Sim or Replay.
- **May not:** Run `data mirror`, `data resolver snapshot`, or `data exchange promote`, or write under `mirror/` or `exchange/`
  (P4 FFOREST-REF-330); bypass `T4Banned` refusals; run `PLT_CN`-to-pixel/lidar/NAIP joins; access unstripped parcel
  PII; read held-out selections or sealed-world seeds under `fforest-sealer` (INV-P1); overwrite a pinned vintage
  snapshot; or promote a `synthetic: true` artifact or `Assertion` parse into `Measured`/`ModelledCalibrated` without
  deterministic reconciliation or human adoption.

### 33.8 At-risk mirrors, validation corpora (MVC-0/1/2), paywall proxies, and AnalogMillUniverse

**Week-1 mirror (ADR-DATA-04).** The mirror role runs `data mirror --manifest registries/m0_week1_mirror.toml`
for FIADB/POP_EVAL (TX, LA, AL, MS, GA, OR, WA), GHGRP AA, Treesearch and ≥2 loblolly RDA trials, TreeMap,
TPO and IDS with extents, LANDFIRE/LCMS plus wedge SSURGO, TTPT, LDAF, WA DNR, BCTS, BC IAM and MVC-0 drivers.
FMT-MIRROR-WEEK1-1 (BD-115) rows are typed below. An unavailable issue → Pending/268; keep T3 bytes in protected
custody.

```toml
# registries/m0_week1_mirror.toml (FMT-MIRROR-WEEK1-1, BD-115), §30.6 TOML; key (source_id, release), unique
[[source]]
source_id = "…"                 # string: unversioned registries/sources.toml key
url = "https://…"               # string: publisher URL of the release
release = "…"                   # string: publisher release or vintage label requested
terms_sha256 = "…"              # string: 64 lowercase hex, SHA-256 of the terms bytes the request pins
```

**Pre-sale packages (KILL-FCST-2, P2 §10.9).** BD-115 captures WA DNR pre-sale packages raw, and BD-104 captures
BCTS's. BD-104 stages each package as an FMT-SNAP-1 snapshot, runs the FF-ORA `pdftotext -layout` row on it and
stages one FMT-PRESALE-1 manifest per package beside the snapshot. Matching applies NFKC, case-folding and space
collapsing to each text line and to each `registries/presale_headers.toml` header of the package's source. A
package qualifies iff a line holds a `qualifies` header. One that holds only `ambiguous` headers sets `review` and
does not qualify unless the OPEN-FCST-3 owners' decision entry says it does. A failed or empty extraction does not
qualify and names a `reason`.

```toml
# registries/presale_headers.toml (FMT-PRESALE-1 header patterns, BD-104), §30.6 TOML; key (source_id, header)
[[header]]
source_id = "…"                 # string: unversioned registries/sources.toml key of a pre-sale package source
breakdown = "species"           # string: species | grade
kind = "qualifies"              # string: qualifies | ambiguous
header = "…"                    # string: a volume-table header fragment, compared after the normalization above
```

```json
// FMT-PRESALE-1 (BD-104): one P-8 JSON object per pre-sale package. breakdowns: sorted unique breakdowns of the
// matched qualifies headers; patterns_sha256: SHA-256 of the registry bytes; text_sha256: SHA-256 of the
// pdftotext output, null on failure; reason: null, or why extraction failed
{"source_id": "…", "package": "…", "sale_date": "YYYY-MM-DD", "snapshot": "<snapshot id hex>",
 "text_sha256": "<64 hex>", "patterns_sha256": "<64 hex>", "breakdowns": ["grade", "species"],
 "qualifying": true, "review": false, "reason": null}
```

**FS-2 MVC-1 (M3; BD-543 → BD-470).** Compile two synthetic 10,000-acre baskets (separate LandbaseIds):
`Analog-ORCoast` (Clatsop/Tillamook, EPSG:26910 / NAD83 UTM 10N) and `Analog-BCCrown` (Sunshine Coast TSA, EPSG:3005),
both coastal Douglas-fir/hemlock. Freeze FMT-CORPUS-1 source/vintage/terms hashes, grid, masks and seed by
basket before compile. Use sparse 10 m terrain where the cable rule reads it. Keep FIADB and BC populations
separate; missing permission, source or mask holds affected qualification with 267 for absent required inputs.

**Minimum Validation Corpora (MVC-0/1/2; ADJ X4 #1, #7, #8):**

| Tier (Milestone) | Pinned Datasets Included (metadata/gotchas: App. E.2–E.6) | Licence Tiers | Role & Resolution Scope | Epistemic Ceiling |
|---|---|---|---|---|
| **MVC-0** *(M0–M1, Wedge 1)* | FIADB (`TX,LA,MS,AL`, pinned `EVALID`, `STDORGCD=1/0`), USFS RDA (≥ 2 trials), TreeMap 2023, 3DEP 30 m/10 m DEM (ADR-DATA-07), USFS ECOMAP 2007 (`EcoUnitCode`), SSURGO `forprod`, LF 2025 CONUS Final, LCMS v2025-11, TIGER/Line + EDW roads, TTPT, LDAF, TPO receipts, EPA FRS/ECHO/GHGRP, EIA-63C, CBP, DOE BT23, Treesearch, BLS QCEW/OEWS, EIA PADD 3 diesel, WA DNR, BCTS, BC 2026 IAM, Daymet V4 R1, PRISM 800 m, BLS `WPU0811` & Census NRC (FRED cross-check), FPA-FOD, Forest ownership 2017, TFS Harvest Trends, TX/LA tax tables; `M-FVS-SN` Rust lift + offline FVS Oracle (ADR-DATA-08). | T1, T2, T3 (0 T4) | Retrospective: `C >= 30` TX/LA county clusters + Gulf South (`TX,LA,MS,AL`) holdout (GATE-GROW-HOLDOUT-01) + RDA trials (tests BET-DATA-1). Prospective: per-domain lanes starting M0 (§33.9, P2 §10.4). | See Paywall Proxy table below (L3 max). |
| **MVC-1** *(M2 FS-1; M3 FS-2)* | Adds 3DEP lidar (COPC), 1 m DEM & CHM, FIADB (`GA,OR,WA`), MTBS, NHDPlus HR (Rel. 2; FS-1 stream crossings), WRC FSim, HURDAT2, Storm Events, USDM, NTAD, HLS v2.0, Sentinel-1/2, GEDI (`<= 51.6°N` mask), BC (VRI 2025 R1, BEC/SIBEC, RESULTS, Cutblocks, LidarBC, Coast 2026 IAM, primary mill list [U]), CanLaD v1.1, SCANFI v2, NBAC, BBER OR/WA mills, EDGAR/SEDAR+ (`REIT-MACRO-CHECK`), FR AD/CVD & Sec 232. | T1, T2, T3 (0 T4) | Full FS-1 (100k ac) spatial & catastrophe backbone (1984–2025 blocks, ADJ X6), PNW/BC hindcasts, annual disturbance monitors. Lidar, 1 m DEM/CHM and Sentinel keep native support (`ProductRecord.native`); only the consuming §13 process resamples (FS-02). | See Paywall Proxy table below (L3 max). |
| **MVC-2** *(M4, Contingent Private)* | Optional partner cruises, scale-ticket pairs and mill recovery logs under §28.11. | Tenant-private permissions; T4 stays out of public tiers; a tenant overlay holds only entitled sources (274). | L4 review only for covered metrology strata and an independent holdout. | L3 when OPEN-DATA-8 remains open. |

**REIT-MACRO-CHECK (M2, BD-907; KILL-WOOD-2).** The mirror role snapshots each WY and RYN 10-K (PCH: filed before
2026-01-30) whose fiscal year has a pinned TTPT issue as FMT-SNAP-1 (stream `us.sec.10k.south`, release =
accession; a 10-K/A is Restated, 270). The Southern-segment $/t and tons per product with sale basis (P3B §17.5) enter
as a csv FMT-DIALECT-1 transcription citing accession and table, each a facts-only T3 `Claim` (264 on
raw export) only once matched in the snapshot text.

**Paywall Proxy Ledger and Honest Open-Data Calibration Ceilings (Falsifier (b), E256–E283, R6 §3):**

| Paid / Restricted Source (T4) | Free Public Proxy (MVC-0/1) | Honest Open-Data Epistemic Cap (L3 max) |
|---|---|---|
| **Timber Mart-South** (South stumpage) | East TX TTPT (primary), LA LDAF (VAL), FIA/TPO, WY/RYN 10-K check (M2+). | `ModelledCalibrated` on TX TTPT (descriptive inside 24 mo); `Estimated` outside TX. |
| **Forest2Market** (delivered logs & haul) | Bottom-up: stumpage + BC IAM / BT23 / Treesearch / QCEW / EIA diesel. | `ModelledUncalibrated` (`±25%` UU band); no free Southern delivered-log series. |
| **Random Lengths / FEA / RISI** | FRED `WPU0811`, pulp/panel PPIs, public issuer filings, AB dues / ON residual value. | `ModelledCalibrated` on index; `Estimated` on item-level grade spreads. |
| **Forisk / Fastmarkets Mill DB** | `AnalogMillUniverse` below (EPA FRS/ECHO/GHGRP, EIA-63C, CBP, BBER, TPO, `mill_events.toml`). | `Estimated` / `Assumed` (analog mills only; zero private BF recovery logs). |
| **NCREIF / Regrid** (deals & parcels) | SEC deal proxies, state trust sales, Forest Legacy, PII-stripped state parcels. | `Estimated` / `Indeterminate` on local HBU & transaction comps. |
| **PTAEDA4 & Coop Trials** | FIA-calibrated `M-FVS-SN`, USFS RDA trials, 3-PG (T3). | `ModelledCalibrated` inside FIA/RDA box; `Estimated` on unstudied genetics/fert. |
| **Exact FIA / Private Cruises / CME** | Perturbed FIA + TreeMap aggregates; synthetic cruise obs (MVC-0) / 3DEP (MVC-1). | Aggregate-only; L4 Validated strictly deferred to contingent MVC-2. |

**AnalogMillUniverse (§18 and §19.3).** Ingest builds one artifact per wedge and as-of date. S0
`fforest-core::data_contract` owns these wire types. Main projects them to §19.9 (`ReceiptObservation`,
`CapacityBelief`, `EventClock`), keeping cell, receipts, verified capacity and evidence. M0 has no economic-capacity
rule; §18 supplies it downstream at M2.

```rust
pub enum MillJurisdiction { Us([u8; 2]), Canada([u8; 2]) } // uppercase postal codes
pub enum MillEventKind { Open, Close, Curtail, Resume }
pub enum MillEventRevision { Announced, Revised, Canceled, Restated } // all but Announced name `supersedes`
pub struct AnalogMillNode { pub id: String, pub kind: ProductClass, pub haul_cell: CellId,
    pub facility_group: String, // alias family shared by one facility's class nodes
    pub receipts: ExactQty, pub receipt_year: u16, pub receipt_class: EvidenceClass, // throughput, not capacity
    pub capacity: Option<ExactQty>, pub capacity_class: EvidenceClass, // Some only from verified evidence
    pub opened_at: Option<ForestTime>, pub residue_outlets: Vec<String> }
pub struct AnalogFringe { pub kind: ProductClass, pub haul_cell: CellId, pub remainder: ExactQty,
    pub facilities: u32, pub cap: ExactQty } // unselected reachable receipts; cap bounds each facility
pub struct AnalogMillEvent { pub node: String, pub kind: MillEventKind, pub at: ForestTime,
    pub document: CivilDate, pub available: ForestTime, pub revision: MillEventRevision,
    pub supersedes: Option<Digest32>, pub shifts: Option<u8>, pub end: Option<ForestTime>, pub evidence: Digest32 }
pub struct AnalogMillUniverse { pub version: u16, pub id: String, pub wedge: String, pub as_of: ForestTime,
    pub nodes: Vec<AnalogMillNode>, pub fringe: Vec<AnalogFringe>, pub out_of_radius: Vec<(ProductClass, ExactQty)>,
    pub events: Vec<AnalogMillEvent>, pub sources: LicenceSet, pub label: Label }
```

1. Frame FRS/ECHO + EIA-63C + biomass co-gen on NAICS 2022 → `ProductClass`: `321113` → `Sawlog` (plus `ChipNSaw`
   when state TPO splits pine chip-n-saw, else `Sawlog` `Assumed`), `321212`/`321219` → `Panelwood`, `3221` →
   `Pulpwood`, `EIA-63C` → `Pelletwood`, woody co-gen → `Biomass`. Multi-class facilities emit one node per
   `(facility_key, ProductClass)` sharing one `haul_cell` and alias family `<alias>-<class>`. Dedupe via protected
   crosswalk; allocate state-wide before §19.3 haul filtering. Admit BC/BBER only with matched regional receipts,
   unit and year. `opened_at` defaults `None`; `residue_outlets` stores promoted S0 aliases (`AnalogMillNode.id`,
   wrapped by §19.3). S0 `FiaPairCorpus` (§14.4) crosses as FMT-FIAPAIR-1 (INV-SUB-1), pinning volume edition on
   parity (258) and keeping effective releases and `EcoUnitCode` within support.
2. FMT-MILLEVT-1 (`registries/mill_events.toml`) has exactly the `[[event]]` keys below; unknown keys, bad dates
   or shifts and same-date conflicts refuse **FFOREST-REF-272**, never 260.
   ```toml
   # registries/mill_events.toml (FMT-MILLEVT-1, BD-105), §30.6 TOML
   [[event]]
   facility_key = "…"              # string: protected facility key
   kind = "close"                  # open | close | curtail | resume
   effective_date = "YYYY-MM-DD"   # string date
   document_date = "YYYY-MM-DD"    # string date
   available_date = "YYYY-MM-DD"   # string date: first evidenced public availability, ≥ document_date
   source_kind = "warn"            # warn | sec_8k | issuer_notice
   receipt_sha256 = "…"            # string: 64-hex Sha256 of the mirrored primary document
   revision = "announced"          # optional: announced (default) | revised | canceled | restated
   supersedes = "…"                # string Sha256: the superseded row's receipt; required unless announced
   shifts = 1                      # optional u8 ≥ 1
   end_date = "YYYY-MM-DD"         # optional string date > effective_date
   ```
   A conflict is two rows with one (facility, effective date, kind) and no `supersedes` link.
   `notice_days` is derived display only. Sort by `(effective_date, facility_key)`; replay filters `available`
   before applying `at` (§19.3 `EventClock`, EC-07); emit post-`as_of` events only for retained aliases; future
   openings require a bound capacity card.
3. Allocate state × product **mill receipts** (exclude residues and origin-side production) in their native
   exact quantity basis using EIA-63C or GHGRP AA weights only with complete positive same-year coverage.
   Otherwise use equal weights, Assumed. Allocate integer quanta by largest remainder, ties by private key.
   The result is the node's `receipts` (Estimated, or Assumed under equal weights): throughput ≈ capacity ×
   utilisation, so it bounds a compatible historical episode from below and is never a capacity (App. E.2;
   EC-05). `receipts.unit` feeds §19.3 `ReceiptObservation.per` unrescaled. `capacity` is `Some` only from a
   verified production disclosure or equipment record (e.g. EIA-63C pellet capacity) with its own class; otherwise
   §19.3 draws `CapacityBelief` scenarios over regional total and cross-facility split. Fixture
   `receipts_not_capacity`: equal 100 kt receipts with verified capacities 200 and 105.26 kt (50% and 95%
   utilisation) keep distinct digests and capacities through FMT-MILLU-1; without that evidence both carry
   `capacity: None`, never 100 kt.
4. On the complete frame, require |allocated−receipts| ≤ 0.001 × receipts, zero allocated at zero receipts, and a
   nonempty frame for positive receipts. Compare exact county CBP establishment counts only for aligned
   year/NAICS/support. For Redacted or absent counts, use an independently published like-for-like upper bound if
   available; otherwise record the county FIPS in the private audit and check the comparable state count. If that
   count is also unavailable, retain Unknown coverage and lower the receipt class to Assumed. An excess or
   conservation failure is 271. Store expected and allocated ExactQty, basis, scope and reasons in the ingest-only
   audit. Group rows are keyed by (MillJurisdiction, ProductClass, reference year); each binds observed/allocated
   ExactQty, sorted missing/redacted county FIPS (five digit strings), source SHA-256s and verified/unknown count-cap
   state. Main receives the audit disposition, not the keys.
5. Select five reachable mills by receipts then stable private key; replace the last selection with the largest
   reachable pulp/pellet outlet when none was selected (EC-23: a synthetic wedge topology, not the market).
   Unselected reachable facilities form one `AnalogFringe` per (product, haul cell): summed receipts, count and
   `cap`, the smallest rank-selected receipts, which bounds each by the selection rule. Unreachable receipts go to
   `out_of_radius`. Before perturbation, retained + fringe + out-of-radius equals the allocated frame per product
   (else 271), so five aliases never imply five mills and no mass vanishes. Alias by rank within the universe; use
   only sealed synthetic haul cells and Philox rank keys under INV-DATA-7, read from the sealer's FMT-MILLKEY-1
   file (§27.7, §30.5). That file is owned by `fforest-mirror` with mode 0400, so this keyed step runs
   only as `fforest-mirror` (effective uid; 330 otherwise); main never receives the key or the private
   crosswalk. Draw equal arms uniformly on the §33.11
   split band (E[u] = 1; no draw within ±2%) for aliases and fringe rows. Release only after §33.5 residual identity
   scan (266) and OPEN-DATA-10's same-cell candidate check.
6. FMT-MILLU-1 is the version-1 §12.4 canonical JSON payload in FMT-CAS-1 (MillJurisdiction per P-8:
   `{"Us":"5458"}`; FMT-MILLEVT-1 dates are UTC: `at` is 00:00 of the date, `end` and `available` 00:00 of the next
   day; `evidence`/`supersedes` are FMT-CAS-1 roots of the mirrored documents); sort nodes by alias, events by date,
   alias and kind. No private crosswalk, exact locations or unperturbed facility allocations cross. The public
   manifest binds the promoted digest. Fixture `mill_universe_2county`: one closed mill drops; 1.00/0.60 M t/yr
   receipts allocate 0.50/0.50/0.60 before perturbation. A suppressed county passes under a valid state cap;
   state cap breach and removal of a nonzero allocated row before step 4 each return 271. Three aliases promote
   and read in main; a planted real name returns 266. Fixture `mill_universe_fringe`: eight reachable sawmills of
   5 × 100 and 3 × 50 kt (no pulp or pellet outlet) keep five aliases and one fringe row (150 kt, 3, cap 100 kt);
   dropping it returns 271, and §19.3 bounds the unperturbed frame's HHI 1,360.95 in [1,183.43, 1,479.29]
   (`r6_P5_checks.py`). No fixture evidences production anonymity.

### 33.9 Resolution-lane cadence and statistical power

**Capture and settlement (BD-432, DESIGN).** Ingest records publisher release id, observation bounds (the Time cells
of the blob's EmittedRows; the Snapshot has no such field), blob SHA-256, retrieval and terms in the promoted
FMT-SNAP-1 bundle; with no ledger, it emits the bundle's SnapshotId (P2 §12.4)
and no witness. Earliest independently evidenced publisher issue is First: its `published.lo` is the later of the
period close (auctions: the auction day) and the `RecordTime.lo` of the last fforest-mirror attempt that reached the
publisher without finding the issue, its `published.hi` is the first capture's `RecordTime.hi`, and a date the
publisher states sets neither bound. A later fetch after a missed issue stays missing unless the original issue is
independently recovered: a mirrored archive copy timestamped no later than the slot's `expected_available` upper bound
with the late fetch's SHA-256. A repeated hash deduplicates; a changed hash for the
same release is Restated, 270, and preserves the first score. 268 records fetch failure. At import main verifies
source, digests and mirror principal and checks the registered publisher issue id and vintage policy (258 if
unpinned), then appends P2 §12.4's `SnapshotImport` record to `CELL-FCST` and witnesses the SnapshotId as
FMT-WITNESS-1 (GitReceive until OPEN-AUTH-10); a late import raises only the witnessed bound, not First. It uses
P2 §10.3/§10.6 to resolve and score.

Driver `fforest-cli::forecast_settle` (U layer, §31.5) calls `fforest forecast score --lane <l>` for P2 §10.6 once
per registered `UpdateUnit` over the frozen due roster in `ResolutionOrder`, persisting the FMT-SETTLE-2
(`SettlementReceipt`) record (`RecordTime` owned by §8.5). Identical input returns the existing digest; changed
evidence for a committed ordinal refuses 219. Each receipt binds snapshot refs and due slot states; P2
ADR-FCST-04/§10.6 own scoring, missing-slot imputation, Void/Redacted/revision counts, `n_eff`, MDE and eligibility.
The ingest campaign supplies snapshots and reports counts. KAT `campaign_two_blocks` (`r4_p5_checks.py`): Brier
paired loss `(1,0)` + one missing slot yields `d_mean = 0.0` (`x = 0.5`) in block 1; single `(1,0)` yields
`d_mean = 1.0` (`x = 1.0`) in block 2; a restatement adds no settlement; model prior → 256; outside `LossSpan` → 231.

**Data-lane supply quirks and exogenous macro/trade lane specs (complementing P2 §10.4–10.5):**

| Resolution lane | Supply-side facts, vintage rule & scoring scope |
|---|---|
| **WA DNR & BCTS** (C062; streams `wa.dnr.auction`, `bc.bcts.auction`) | Pin official auction lot outcomes, including no bids; appraisal and issued/auctioned volumes are different. Preserve USD/MBF and CAD/m³ as released. E.7 supplies endpoints; lag is measured from exact lot/issue dates. |
| **FIA panels / GRM** | §10.4–§10.5 own lag and independence estimates. Pin availability interval, plot measurement date and EVALID; no cross-edition aggregation. |
| **TTPT & LDAF** | TTPT observed 46–72 d (median 50, C058); the §10.4 27–88 d input is a separate scheduling envelope pending an issue-by-issue calendar. Measure from period close to evidenced original release, keep re-posts separate, and hold any strict eligibility with unknown first release. LDAF: ADR-DATA-02. |
| **LANDFIRE Dist, NBAC & MTBS** (streams `us.landfire.dist`, `ca.nbac.burned`, `us.mtbs.burned`; IDS extent `us.ids.extent`) | Pin versions and survey scope. §10.4 owns release lags and eligibility. |
| **BLS PPI & Census starts** | Archive BLS WPU0811 and Census NRC first releases; pin HOUST only as a comparison and log revisions (270). |
| **Federal Register AD/CVD & §232** (E268, E290–E292) | Pin each final action at publication; count and use: P2 §10.4 (descriptive interval, never a gate). |

### 33.10 Gates, kills, bets, and pre-mortem hooks

| ID | Type | Threshold / trigger & pre-computed arithmetic | Fallback / disposition | Milestone |
|---|---|---|---|---|
| GATE-DATA-01 | Compliance | All planted controls return their specific §33.6 refusals. Real guarded lanes record zero admitted T4, missing notices, prohibited joins or protected-text hits. | Hold M0 exit if any check fails. | M0 / each candidate revision |
| GATE-DATA-02 | Capture | Every §33.8 manifest entry verified at Week 2; missing → 267, tampered → 218, fetch failure → 268. Record pending sources and affected fits. Pass: no 267 or 218 and every 268 row's dependents held; Fail otherwise. | Hold dependent calibration. | M0 Week 2 |
| GATE-DATA-03 | Corpus | Timely hashed Oracle Landbase is Transferred (FFOREST-REF-553 on conversion error); MVC-0 promotes with each required source, 0 row loss, EVALID/vintage isolation, §33.8 mill KAT and mask coverage. References §14 FVS parity. | Use Landbase for trial replay; certification remains held (259). | Month 3 Landbase, M1 MVC-0 |
| GATE-DATA-04 | Supply | Report due/captured/missing/revised by lane; each first issue verified/witnessed before scoring. Planted cross-pool → 262; weak lane → P2 226. | Missing and underpowered lanes retain frozen roster. | M2 (M4 re-check in GATE-LIVE-01) |
| KILL-DATA-01 | Wedge | <20 TX counties or <200 valid 2015–2025 pairs on pinned `EVALID` (§14 eligible, OPEN-DATA-1); or TTPT suspended or >50% of the registered TTPT dialect's product × region qty cells `Redacted` in each of the last two expected consecutive issues (archived releases accepted at M0). | LA-only fail → East TX; TX FIA fail → pooled Gulf South (`Transferred`); TTPT fail → frozen Replay prices, current `Indeterminate` (no LDAF swap). | M0/M1; on release |
| KILL-DATA-02 | Erosion | Official halt, or age since last required publication >24 mo in ≥3 registered states. | Freeze vintage; availability-time only and ModelledUncalibrated beyond it. | M2+ |
| KILL-DATA-03 | Revocation | Excluded terms or evidence of a protected linkage. | Immediately block source and reverse dependency closure by digest; append tombstones (FMT-DATATOMB-1: append-only P-8 NDJSON `mirror/tombstones.ndjson` written by `fforest-mirror`; each line {seq, prev, target, cause, evidence_sha256, at}, `prev` the derive_key("FMT-DATATOMB-1") of the previous line) and withdraw served exports (`data exchange withdraw`; a tombstoned input refuses 275), retain restricted receipts, then rebuild from eligible inputs. | Continuous |

FMT-DATATOMB-1 journal lines (B3D-WP-03-57; `fforest-mirror` appends them through BD-117's `data exchange withdraw`):

| Field (FMT-DATATOMB-1 line) | Meaning |
|---|---|
| `seq` | the line's sequence number in `mirror/tombstones.ndjson`, FMT-DATATOMB-1's append-only P-8 NDJSON journal; the first line is 1 |
| `prev` | `derive_key("FMT-DATATOMB-1")` of the previous line; null on the first line |
| `target` | `{"Source":"<source id>"}` or `{"Entry":{"format_id":"<id>","digest":"<hex>"}}` (P-8 externally tagged) |
| `cause` | the KILL-DATA-03 trigger, as the P-8 string ExcludedTerms or ProtectedLinkage |
| `evidence_sha256` | SHA-256 of the evidence, such as the owner or counsel terms record |
| `at` | when the line was appended, RFC 3339 UTC to the second with `Z` |

- **Bets (HYPOTHESIS):**
  - **BET-DATA-1** (M1, month 6): MVC-0 (§33.8) grounds `Analog-SabinePine-01` with 0 T4 taint and passes
    GATE-DATA-01..03 without pure-Rust raster infrastructure blocking M0 (*Falsifier:* KILL-DATA-01 or GATE-DATA-01/03
    fail).
  - **BET-DATA-2** (M2/M4): Each eligible FIA and auction lane earns P2’s registered power gate inside 24 months. TTPT
    stays descriptive. Falsify on KILL-DATA-02 or any claimed lane short of its registered power/observation roster.
- **Pre-mortem hooks:** PM-4 (RISK-07, RISK-08) and PM-6 (RISK-03; per-domain reporting, FFOREST-REF-262),
  §38; the data-lane responses are ADR-DATA-03 and ADR-DATA-04.

### 33.11 OPEN items

| ID | Question | Owner | Deadline | Deciding evidence | Fail-closed default |
|---|---|---|---|---|---|
| OPEN-DATA-1 | Confirm East TX + W. LA FIADB planted-loblolly (`STDORGCD=1`, `FORTYPCD=161`) county cluster count `C` and valid 2015–2025 remeasured plot-pair count (OPEN-B5-1). | Data Lead | M0 Week 3 | Executed SQLite query log + SHA-256 manifest in `docs/delivery/`. | Trigger KILL-DATA-01 and its fallback. |
| OPEN-DATA-3 | Retired alias of P3B §19.14 `OPEN-MKT-2` (trade-remedy AR7/§232 terms). | Market Lead | M1 | See §19.14. | See `OPEN-MKT-2` (§19.14). |
| OPEN-DATA-4 | Resolve LidarBC/SIBEC exact terms, admitted VRI edition, ECOMAP crosswalk, new TreeMap/SSURGO releases, BC mill activity and GHGRP AA coverage | Data Lead | M2 | Publisher receipts and typed layer/coverage checks | Older registered pins; exclude unresolved BC layers and use synthetic mill frame until admitted. |
| OPEN-DATA-5 | Snapshot official 16 U.S.C. § 1642(e) and 7 U.S.C. § 2276(a)(1)–(2), (d)(10) for admission | Data Lead | M0 Week 2 | Office of Law Revision Counsel source and SHA-256 | Apply G-DATA-CONF. |
| OPEN-DATA-6 | TTPT delivered-price series and WA/BCTS/BLM/IDL release dialects, counts and first-available dates | Data Lead | M0 Week 3 | Per-issue parse/capture receipts; WA endpoint in E.7 | TTPT stumpage-only; auction volumes are planning estimates until roster capture. |
| OPEN-DATA-7 | OR/WA POP_EVAL and empirical ICC / design effect | Stats/Data Lead | M1 | Mirrored POP_EVAL edition and residual ICC | P2 §10.4 conservative cluster plan; no stand-alone underpowered lane. |
| OPEN-DATA-8 | Fund/admit independent private MVC-2 metrology | Owner | M2 | Agreement, authority and covered strata | L3, no T4 intake. |
| OPEN-DATA-9 | Define network-egress confinement for sealed confirmation sessions so agents cannot fetch underlying public corpora during scoring (INV-DATA-7). | §27/§28 Lead | M1 (month 6) | Container/sandbox policy + GATE-SEAL-01 check. | No network egress during confirmation sessions. |
| OPEN-DATA-10 | Analog release linkage audit and tolerance | Data Lead | M1 | On the protected frame, compare every alias against every plausibly matching public capacity in its cell and product; any ±2% match or unique candidate after joins holds release (266). | Split band `[0.85, 0.98] ∪ [1.02, 1.15]`, residual tolerance `0.1%`; use a fully synthetic frame when the audit is absent or fails. |

### 33.12 What it does not claim

No legal advice (`LicenceTier`/App. F are engineering guardrails; commercial export, OPEN-SUB-RIDER and OPEN-AUTH-6
require counsel); no paid-series parity (§33.8 caps bind); no single-pixel TreeMap truth or FIA de-fuzzing
(E253/E255); TTPT/LDAF stay descriptive (other lanes require P2 eligibility/frozen roster); no zero-from-absence
(`NotObservable`) and no L4 `Validated` status without MVC-2 metrology.

---

## Appendix E · Public-data catalog

### E.1 Catalog conventions and status codes

This is the admitted and candidate US/Canada catalog (E249–E294). **V** = publisher/series verified; **P** =
endpoint or release confirmed, with terms, coverage or dialect pending; **U** = candidate; **B** = T4 refused.
SEED/CAL/VAL/DRV/CON = seeding/calibration/validation/driver/constraint. Obs? summarizes the named fields'
`EvidenceMethod` (§33.4): Yes = direct measurement, administrative report of that quantity or registered
design-based estimate; Retr = sensor retrieval of that quantity; No = model-based, imputed or simulated; Mixed = per
product, stated in the row or in its `ProductRecord`s.
A catalog listing alone grants no gate admission.

**Binding tier rules on `registries/sources.toml` (FMT-DATASRC-1):** (1) One `source_id`, one `LicenceTier` (a catalog
row naming multiple publishers expands to separate `source_id`s). (2) Status B ⇒ `T4Banned`. (3) Status U or any
unverified licence/terms ⇒ `T3IsolatedOrFactsOnly { FactsOnlyNoRawExport }` until a `terms_sha256` snapshot proves
otherwise. (4) A US federal work is T1 (17 U.S.C. § 105) only if its terms page names no third-party restriction (E279:
never infer from `.gov`). (5) Derived artifacts: INV-DATA-1.

Lag and power: P2 §10.4–10.5.

### E.2 US Forest Service inventory, management, disturbance, and science archives

| Source (Owner) | Coverage, Resolution, Vintage | Licence / Tier | Status | Obs? | Roles & MVC | Key Gotchas / Anchors |
|---|---|---|---|---|---|---|
| **FIADB & NSVB** (USFS FIA) | State SQLite/CSV (`SQLite_FIADB_<ST>.zip`; TX 754.6 MB 200 OK; regional panel cycles vary [U]); **NSVB** (Westfall et al., `WO-GTR-104`, national volume/biomass/carbon system) | T1 (17 U.S.C. § 105); microdata restricted | **V** | Mixed: tree/plot measurements Yes, EVALID estimates design-based, NSVB volume/biomass/carbon model-based (No) | SEED/CAL/VAL (MVC-0/1) | ≈1 plot/6,000 ac; 0.5–1 mi fuzz + ~20% private swap (252, E253, 7 U.S.C. § 2276). Pin `EVALID` (257) & `MODIFIED_DATE` batch revisions (270); never mix NSVB editions (113). |
| **EVALIDator / FIADB-API** (USFS FIA) | State/county design-based totals + SEs (`fiadb-api/fullreport` REST JSON) | T1 | **V/P** | Yes | VAL, CAL (MVC-0/1) | Rate-limit; pin `EVALID`; moving windows dilute annual GRM signal (C054). |
| **rFIA / FIESTA** (Stanke / USFS) | R packages for offline design-based FIADB estimators | GPL (T3) | **U** | N/A | Offline VAL oracle (MVC-0) | T3 subprocess only (264); `rFIA` maintenance intermittent (R6:53). |
| **TPO / NRUM** (USFS FIA) | Annual modified stratified random sample of primary wood mills (roundwood origin, receipts, residues, flows) | T1 aggregates | **V** | Yes | CAL, VAL (MVC-0/1) | Individual mill info statutorily confidential (7 U.S.C. § 2276; suppressed cells → `Redacted`); bind year/unit; receipts ≠ capacity. |
| **NWOS** (USFS FIA) | Private ownership sizes, objectives, harvest intentions (`2013, 2018, 2023` dashboard) | T1 | **V** | Yes | SEED (MVC-1) | Microdata restricted (E278); survey weights mandatory (R6:55). |
| **Forest ownership circa 2017** (USFS NRS, `RDS-2020-0044`) | CONUS 250 m, eight ownership types incl. corporate, TIMO/REIT, family | T3 until `terms_sha256` confirms federal T1 | **P** (URL 200) | No | SEED (MVC-0, §19/§27) | Modelled from FIA and parcels (`ModelBasedEstimate`); never a per-parcel owner claim. |
| **RPA Assessment** (USFS) | 2020–2070 regional/national timber & land-use scenarios (`GTR WO-102`) | Public domain (T1) | **V** | No | DRV, VAL (MVC-1) | Coarse scenarios, not forecasts; 2030 edition pending (R6:56). |
| **TreeMap 2023** (USFS GTAC / Fire Lab) | CONUS 30 m imputed FIA plot/tree lists (`RDS-2026-0038`, pub. 2026) | Public domain (T1, cite) | **V** (E285) | No | SEED (MVC-0) | Aggregate use only (FFOREST-REF-255); inherits FIA fuzzing (E255); check EE `2026-1` (OPEN-DATA-4). |
| **BIGMAP** (USFS FIA) | CONUS 30 m AGB for `327` species (`~2014–2018`) | Public domain (T1) | **P** | No | SEED prior | Static vintage; superseded by TreeMap (R6:58). |
| **FIA Carbon / Res. Bull. WO-103** (USFS) | National forest GHG flux 1990–2024 (pub. 2026-07) | Public domain (T1) | **V** | No | CAL, VAL (MVC-1) | Do not splice across editions; authoritative US flux source ambiguous vs EPA (`R6:59, 192`). |
| **FACTS / EDW Harvest & Roads** (USFS) | NFS harvest/silviculture polygons (`EDW_TimberHarvest_01`), NFS road lines, Roadless Areas | Public domain (T1) | **V/P** | Yes | SEED, CAL, CON (MVC-0/1) | Polygons incomplete & mix planned/accomplished (`SUID` join); Roadless rescission proposed 2026-08-20 (`91 FR 53827`, not final, R6:70). |
| **USFS ECOMAP Ecological Subsections 2007** (`S_USA.EcomapSubsections`, Cleland et al., GTR WO-76) | CONUS polygons (`1,233` features, NAD83 `EPSG:4269`); `ECOMAP07` (2007-01-01, EDW rel. 2017-05-04, 26.1 MiB shapefile ZIP); refresh: `"As needed"`; EDW also lists `Ecomap 2025` | Public domain (T1, constraints `"None"`) | **V** (HTTP 200 2026-11-28) | No | SEED, CON (MVC-0/1, §13/§14) | Pin **2007** (`FVS-SN sn/dgf.f` maps 1995/2007 `EcoUnitCode`s; 2025 crosswalk in OPEN-DATA-4); unknown subsection → `Unknown` (P3A §13 step 8). CONUS-only; 4 URLs verified 200 OK in E.7. |
| **USFS Cut & Sold / Forest Sale PDFs** | Quarterly/annual federal volume & bid PDFs (FY2025 cut 2.52 BBF) | Public domain (T1) | **V/P** | Yes | DRV, CAL (MVC-1) | Firewood added to "sold" in FY2023 (series break); decentralized forest PDFs (R6:67–68). |
| **SILVIS WUI Maps** (UW / USFS) | CONUS census-block WUI 1990–2020 (`RDS-2015-0012`) | T3 until verified (U) | **U** | No | CON (MVC-1) | 2020 vintage; census-block geometry (R6:71). |
| **IDS Aerial Survey** (USFS FHP + states) | Annual sketch-mapped insect/disease polygons + survey extents | Public domain (T1) | **V** | Yes | CAL, DRV (MVC-1) | **2025 collapsed** (`<25%` CA, East stopped 2023, E270); always require survey-extent mask (FFOREST-REF-254); 2019 DMSM shift (R6:77). |
| **NIDRM** (USFS FHP) | CONUS 2024–2038 `>25%` BA-loss risk (2012 GIS CC BY 4.0) | CC BY 4.0 (T2, 2012) | **V** (2024 raster P) | No | CAL prior (MVC-1) | Modelled prior, not observation; 2024 raw raster download unconfirmed (E279, R6:78). |
| **LANDFIRE** (USGS / USFS) | Annual updates (LF 2025 CONUS 30 m EVT/EVC/EVH, BpS, FBFM40, canopy fuels, disturbances through FY 2025; LFPS service) | T1 rasters; ref plots restricted | **V/P** | Mixed | SEED/CAL/CON (MVC-0/1) | Pin edition/domain; fuel/veg are modelled priors (256); disturbance tracks fiscal year and shifts definitions across editions. |
| **Wildfire Risk to Communities (FSim)** (USFS) | US burn probability & conditional flame length (270 m FSim upsampled 30 m, 2020 fuels) | **CC BY 4.0** (T2, E279) | **V** | No | CAL, VAL (MVC-1) | Annual mean only (no extreme-year portfolio tail, `B6`); hazard update slated early 2027 (E266). |
| **MTBS** (USGS EROS / USFS) | Fires `>= 1,000 ac` W / `>= 500 ac` E since 1984 (rel. 2026-11-05, `~31k` fires) | Public domain (T1) | **V** (C060) | Retr (dNBR; severity classes analyst-thresholded) | CAL, VAL (MVC-1) | Spectral dNBR (map to mortality via FIA/RAVG); small fires omitted; whole-year lag 21–33 mo (C060). |
| **FPA-FOD 6th ed.** (USFS RMRS, `RDS-2013-0009.6`) | US wildfire records 1992–2020, all sizes (point, size, cause, dates) | T3 until `terms_sha256` confirms federal T1 | **P** (URL 200; newer ed. [U]) | Yes | CAL (MVC-0 E. TX check; MVC-1, §21) | Points, not perimeters; reporting completeness varies by agency/year; join to MTBS by fire id where both exist. |
| **RAVG** (USFS) | Post-fire BA/canopy loss on NFS lands within weeks | Public domain (T1) | **V** | No (BA/canopy loss modelled from RdNBR) | CAL salvage (MVC-1) | NFS lands only (R6:82). |
| **LCMS v2025-11** (USFS GTAC) | US 30 m annual change/cover/use 1985–2025 | Public domain (T1) | **V** | No | SEED, VAL (MVC-0/1) | Fast/slow loss classes, not explicit harvest cause; CONUS ends Sep of final year (E258, R6:83). |
| **USFS RDA, Treesearch & FPL** | DOI datasets (`RDA`), GTR/cost/taper PDFs (`Treesearch`), Wood Handbook `FPL-GTR-282` (2021), Market Review (2022–2026) | Public domain (T1; cite; FPL review cites paid data → T3 facts-only) | **V** (`GTR-282` U) | Mixed | CAL, VAL (MVC-0/1) | Treesearch `"under review"` → mirror M0 Week 1 (R6:90); never redistribute Random Lengths/CME tables quoted in FPL Market Review (E281). |

### E.3 US geospatial, satellite, climate, soils, and regulatory datasets

| Source (Owner) | Coverage, Resolution, Vintage | Licence / Tier | Status | Obs? | Roles & MVC | Key Gotchas / Anchors |
|---|---|---|---|---|---|---|
| **3DEP Lidar & DEMs** (USGS) | QL2+ project lidar (TNM; AWS `usgs-lidar`: public EPT octrees, Requester-Pays raw LAZ 1.4); 1 m DEM + 1/3- and 1-arcsec seamless DEM | T1 | **V** | Mixed | SEED, CON (MVC-0/1) | Pin acquisition year, QL & tile footprint; MVC-0 coarse DEM, MVC-1 EPT/LAZ/1 m CHM; AK uses IfSAR. |
| **Census TIGER/Line Roads** (US Census Bureau) | All US; annual vintages; `PRIMARYROADS`/`ROADS` per county | Public domain (T1) | **V** (URL 200) | Yes | SEED (MVC-0, §13/§17) | Private-land haul geometry (`MTFCC` class only, no weight limits or surface class); pair with state DOT inventories in MVC-1. |
| **NTAD** (USDOT BTS) | US rail lines, ports, intermodal terminals | T3 until `terms_sha256` confirms federal T1 | **P** (URL 200) | Yes | SEED (MVC-1, §17) | Network geometry only; no tariffs or capacity schedules. |
| **Annual NLCD Coll. 1.1** (USGS EROS) | CONUS 30 m 1985–2024 (rel. 2025-06-25); supersedes retired **LCMAP** (1985–2021) | Public domain (T1) | **V** | No | SEED, CAL (MVC-1) | Clearcuts appear as shrub/grass (not deforestation); never mix with retired LCMAP (E272, R6:99–100). |
| **NHD / NHDPlus HR / 3DHP** (USGS) | Streams/catchments (`NHD` retired 2023-10-01; `NHDPlus HR` Rel. 2 static; `3DHP` rolling out) | Public domain (T1) | **V** | Yes | CON (MVC-1) | `3DHP` takes years for national completion (E272); state forest-practice stream types override NHD (R6:101). |
| **PAD-US 4.1** (USGS GAP) | Version 4.1 (rel. Mar 2025): US fee, designation, easement & GAP status | T1 (check layer metadata) | **V** | Yes | SEED, CON (MVC-1) | Edition shifts mix DB curation with land change; title records govern real parcels; keep NCED easements separate. |
| **NCED** (partners) | Partial US conservation easements | T3 (partner terms) | **P** | Yes | CON candidate | Incomplete footprints; no raw public mirror. |
| **Landsat C2, HLS v2.0 & NAIP** | Landsat 1972+; 30 m HLS (L8/9+S2); **NAIP** ≤ 3-yr state cycles (2009+), 30/60 cm 4-band RGB+NIR | T1 (credit USDA FPAC-BC GEO for NAIP; HLS T2 S2 notice) | **V/P** | Retr (reflectance) | DRV, VAL (MVC-1) | Pin cloud masks/footprints; NAIP free via USDA Hub/USGS (AWS `naip-*` buckets are Requester Pays); never de-fuzz FIA (252). |
| **GEDI L2A & ICESat-2 ATL08** (NASA) | GEDI `51.6°N–51.6°S` footprints (`L2A V003` active after `2023-03..2024-04` gap); ATL08 global | T1 (NASA Earthdata) | **V/P** | Retr (canopy height, RH metrics) | CAL, VAL (MVC-1) | `> 51.6°N` (N. BC) → `NotObservable` (254, E271); use ATL08 north of `51.6°N`. |
| **GEDI L4A/L4B** (NASA ORNL DAAC) | L4A footprint AGBD predictions with prediction SE; `L4B v2.1` 1 km gridded from L4A | T1 (NASA Earthdata) | **V/P** | No (model-based; one lineage with L2A and its calibration plots) | CAL priors (MVC-1) | Never `Measured` biomass (256); L4A + L4B is one line of evidence (273). |
| **NISAR & Sentinel-1/2** (NASA–ISRO / ESA Copernicus) | NISAR L-band SAR (public 2026-07-20, ~12 d); Sentinel-1C/1D (2026-04-17) & S2 10–20 m | NISAR free (T1); Copernicus (T2 notice) | **V/P** | Retr (backscatter, reflectance) | DRV (MVC-1) | Copernicus derivatives MUST state `"contains modified Copernicus Sentinel data [year]"` (E279). **ESA BIOMASS** [U] does not acquire over NA (R6:112). |
| **Hansen GFC v1.13 & Meta/WRI 1 m CHM** | Global 30 m tree-cover loss 2001–2025 (`v1.13`); global 1 m CHM (2009–2020 Maxar, 2024 rel.) | **CC BY 4.0** (T2, E279) | **V** | No | CAL, SEED (MVC-1) | GFC loss includes rotation harvest, pre/post-2011 break; Meta CHM 2.8 m MAE, saturates in tall PNW conifers (R6:116–117). |
| **NOAA Storm Events & HURDAT2** (NCEI / NHC) | County storm events 1950–pres (new URL 2026-08-25); Atlantic tracks `1851–2025` (2026-02-27) | Public domain (T1) | **V** | Yes | DRV, CAL (MVC-1) | Billion-Dollar Disasters retired 2025 (E272); HURDAT2 is track-only (E267, derive wind swath); align to 1984–2025 common window for joint draws (ADJ X6). |
| **Daymet V4 R1, PRISM 800 m, gridMET & FIRMS** | Daymet 1 km NA 1980–2025 (1950–2025 incl. PR [U]); PRISM 800 m CONUS (free since 2025-03); gridMET 4 km CONUS; FIRMS VIIRS 375 m | Daymet/FIRMS (T1); PRISM (T3 pending raw-redistribution terms); gridMET (T3, U) | **V** (`PRISM` terms, `gridMET` U) | Mixed | DRV, VAL (MVC-0/1) | Separate `source_id`s per publisher; check PRISM raw redistribution terms (R6:120); FIRMS Suomi-NPP stopped 2026-11-02, MODIS ends 2027 → pin NOAA-20/21 VIIRS (E271). |
| **US Drought Monitor** (NDMC/UNL, USDA, NOAA) | Weekly county drought classes `D0–D4`, `2000–present` | T3 until `terms_sha256` snapshot | **P** (URL 200) | Yes (expert-blended) | DRV (MVC-1, §21) | Categorical expert-blended covariate (drought→beetle→salvage lags); never a continuous moisture measurement. |
| **EIA Gasoline & Diesel Fuel Update** (EIA) | Weekly retail on-highway diesel by PADD (`PADD 3` Gulf Coast) | Public domain (T1) | **V** (URL 200) | Yes | DRV (MVC-0, §17) | Weekly and revised; resolves under `FirstPublicationHashed`. |
| **SSURGO / gSSURGO / gNATSGO** (NRCS) | Polygons + tabular `forprod` (Soil Data Access web service 200 OK; annual refresh month [U]); raster derivatives | T1 (cite NRCS) | **V/P** | Mixed | SEED, CAL, CON (MVC-0) | Retain component weights & SI species/basis; sparse `forprod` → `NotObservable` (254); gNATSGO mixes survey/fill resolutions. |
| **EPA ECHO/FRS, TRI/NEI & GHGRP AA** | NAICS `321/322` facilities, permits, pulp biogenic CO₂ (`RY2025` due 2026-10-30) | T1 | **V** (`GHGRP`), **U** (`ECHO`) | Yes | SEED, CON (MVC-0) | Closed mills linger in FRS (E262); GHGRP AA repeal proposed Sept 2025 → Week-1 mirror (E275). |
| **USFWS NWI / ECOS, USACE RIBITS, state BMPs** | **NWI** biannual (May & Oct) HUC-8/state FGDB/GPKG/SHP (watersheds); ECOS critical habitat; RIBITS banks; state BMPs | T1 federal; verify state/partner rows | **V/P** | Mixed | CON (MVC-0/1) | Screening overlay only; field delineations & permits govern site compliance (E.7). |

### E.4 US state stumpage, trust auctions, parcels, macro, trade, and carbon registries

| Source (Owner) | Coverage, Resolution, Vintage | Licence / Tier | Status | Obs? | Roles & MVC | Key Gotchas / Anchors |
|---|---|---|---|---|---|---|
| **East TX TTPT** (Texas A&M Forest Service) | East TX bimonthly + annual volume-weighted stumpage (`<= 60` cooperators, `5` products, `4–83` sales/avg; latest `2026 Jul–Aug`) | Free PDF (T3 facts-only) | **V** (E289, C058) | Yes | **Primary South CAL/DRV** (MVC-0) | Thin samples; `$/ton`; prior periods revised (fn. 4, C056); delivered-price presence [U]; sole primary Southern anchor (ADJ X4 #1, C100). |
| **TX A&M Forest Service Harvest Trends** | Annual Texas timber removals and delivered value by county and product | State PDF (T3 facts-only) | **P** (URL 200) | Yes | CAL, VAL (MVC-0, §19) | Annual TPO cross-check; audit for TMS-derived tables before ingest; separate volume and value dialect rows. |
| **LA LDAF Quarterly & Severance** (LA Dept. Ag & Forestry) | Quarterly bid/negotiated stumpage (5 areas × 8 products) + annual 2026 severance | Free PDF (T3 facts-only) | **V** (C058, C100) | Yes | **VAL only** (MVC-0) | Verified `6/15 (40%)` & `8/15 (53%)` pine suppression Q1/Q2-2026, `-28%` Q1 revision, `$/MBF Doyle` & `$/cord` (C100); requires `Redacted` + `OutcomeVintageRule`. |
| **TX Comptroller & LA Tax Commission Timber Values** | Annual per-acre timberland productivity/use tax values by region & soil/site class (two `source_id`s) | State public (T3 facts-only) | **U** (portals 200) | Yes | DRV (MVC-0, §20/§25) | Property-tax bases for carry cost, not market prices; millage is per taxing unit; pin statute edition. |
| **TMS-derived Extension issues** | MS State, UADA and LSU AgCenter issues carrying TMS data | T4 for the TMS content and mixed issues that cannot be separated at source | **B** | Yes | Excluded (251) | A freely accessible PDF or TMS public bulletin does not grant harvesting, fitting or redistribution rights. Use the independent LDAF agency series. |
| **State price reports & auctions** | NC/OK/PA/OH/MI/WI/ME; MN DNR auction price review, NYSDEC stumpage survey and state sale awards; NH DRA assessed stumpage | T3 facts-only per publisher; classify each series and reject TMS-derived issues | **V/P** | Yes | Regional CAL/VAL candidates | Keep bid/award, survey and tax schedules separate; pin species/product and log rule. |
| **WA DNR Trust Sales & FPARS; WA DOR** | Individual auction results/packets; FPARS permit records and semiannual tax schedules | Separate source ids, T3 facts-only until release terms establish T2 | **V/P** | Yes | CAL/VAL, CON (MVC-0/1) | Record lot outcome and bid-basis units; permits are approvals and DOR tables assess tax. |
| **BLM O&C, ODF FERNS/BBER, CAL FIRE/CDTFA, ID IDL, MT DNRC** | Western OR auctions (`FY25` 241 MMBF, `Q1/Q3 2026`), OR harvest/mill census (`BBER`), CA THPs/yield tax, ID monthly endowment sales | Separate `source_id`s: `BLM` (T1); State PDFs/GIS (T3) | **V/P** (`MT` U) | Yes | PNW/West CAL/VAL/CON (MVC-1) | FERNS/CalTREES approvals `!=` harvests; NTMP metadata advises against redistribution (R6:136–146). |
| **Statewide Parcels & Severance Taxes** | Free statewide layers (TX StratMap, NC, FL, MT, WA) + current-use & severance tax rolls | One `source_id` per state; default T3 + `ParcelPiiStripped` | **P/V** | Yes | SEED, DRV (MVC-0/1) | Strip owner names/addresses pre-staging (FFOREST-REF-265, E282); no free national layer (Regrid T4). |
| **Census NRC/HOUST, BPS/PERMIT, CBP, AIES** | Monthly starts (`HOUST` SAAR) & **Building Permits Survey** (`BPS`: monthly, YTD, annual national/state/CBSA/county/place; revision schedule [U]); annual county CBP & AIES | T1 (cite publisher) | **V** | Yes | SEED/DRV (MVC-0/1) | Pin Census first release (FRED cross-check only); CBP small-cell redactions ≠ zero or county cap. |
| **BLS PPI/QCEW/OEWS & EIA-63C/860/923** | Monthly PPI (`WPU0811` softwood lumber, `WPU085` logs/bolts/timber/pulpwood/chips, `WPU0911` wood pulp; **4-mo preliminary revision window**); QCEW/OEWS; monthly EIA-63C pellets | T1 (credit publisher) | **V/P** | Yes | CAL, DRV (MVC-0/1) | Index ≠ transaction price; verify series active after 2025/2026 BLS cuts; EIA-63C covers reporting pellet plants only. |
| **USDA NASS Quick Stats & Census of Ag** | 5-yr Census of Ag + annual sample surveys (Christmas trees, nursery, specialty); REST API (free email key, 50k-row cap) | T1 (credit USDA) | **V** | Yes | DRV candidate | API Value column carries suppression reason codes (`Redacted`, never 0); specialty products do not proxy sawlog stumpage/TPO. |
| **USITC DataWeb & FR AD/CVD + Sec 232** | Monthly HS `4401–4412/47xx`; AR7 finals 2026-10-19 (`24.75%`: CVD `14.11%` + AD `10.64%`); `10%` Sec 232 (`Proc. 10976/11000`) | T1 | **V** | Yes | DRV (MVC-1) | Login.gov for DataWeb API; 2026-11-18 CVD & §232 stacking in P3B `OPEN-MKT-2`; cabinet `50%` 2027-01-01 (E268). |
| **SEC EDGAR & SEDAR+** | `WY` (`0000106535`), combined parent `RYN` (`0000052827`) + OP co-filer `Rayonier, L.P.` (`0001806931`), historical `PCH` (`0001338749`, 8-K `2026-01-30`, `15-12G` `2026-02-12`) | T3 facts-only (SEC UA + ≤10 req/s) | **V** (EDGAR) / **P** (SEDAR+) | Yes | VAL (MVC-1) | Bind CIK, accession & period (pre-2026-01-30 standalone RYN/PCH vs combined RYN; E.7); pin amendments; SEDAR+ rate/terms separate. |
| **CARB, WA Ecology, CAR, ACR, Verra, FSC & SFI** | Compliance offset issuances (Q1–Q3 2026); **WA Ecology Ch. 173-446 WAC** (adopted 2026-06-16, eff. 2026-07-17, C098); **CAR v5.1 (2023-07-20)** (C098); Verra registry (2026-07-27) | CARB/WA WAC (T1/T3 state); CAR/ACR/Verra/FSC/SFI (T3 facts-only) | **V/P/U** | Yes | CAL, CON (M3 carbon) | CAR v5.1 PDF copyrighted (SHA-256 `a852c03d…`, C098); FSC/SFI/Verra restrict bulk commercial reuse & trademarks (E282); never mirror raw PDFs publicly. |
| **DOE BT23 & State Hurricane Assessments** | BT23 harvest/chipping costs (`BioenergyKDF`); AL Isaias (2026, 2.5M t), NC/TN Helene (2024), GA Idalia (2023) | BT23 T1/CC0; state assessments T3 | **V** | Mixed | CAL (MVC-0/1) | BT23 is modelled supply/cost (`ModelBasedEstimate`); state storm figures are agency estimates (R6:272–273). |
| **Paid Series (TMS, F2M, Random Lengths, Forisk, RISI, NCREIF, Regrid, CME, HMR, Argus)** | Commercial price, mill, parcel, return, and futures datasets | **Proprietary (`T4Banned`)** | **B** (E276–E281) | Yes | **Banned** (FFOREST-REF-251) | Excluded from public lane; CME delayed quotes cannot be stored/redistributed (E281). |

### E.5 Canadian federal and provincial forest datasets

| Source (Owner) | Coverage, Resolution, Vintage | Licence / Tier | Status | Obs? | Roles & MVC | Key Gotchas / Anchors |
|---|---|---|---|---|---|---|
| **Canada NFI** (CFS + provinces) | 2 × 2 km photo plots on a national grid, 1,100+ ground plots (listing 2026-04-17), public reports | OGL-Canada (T2) for released records; transfer conditions on requested strata | **V** | Mixed | CAL, VAL (MVC-1) | Request coordinate-bearing data separately. Keep survey times and strata; reports are aggregates, and locations are protected. |
| **SCANFI v2 & NTEMS** (CFS) | Canada 30 m: SCANFI `v2` (`~2020`, rel. 2026-01); NTEMS annual change 1985+, species 1984–2022, structure 2022 | OGL-Canada (T2) | **V/P** | No | SEED, CAL (MVC-1) | Modelled Landsat/photo-plot products (`ModelBasedEstimate`, R6:213–214). |
| **CanLaD v1.1** (CFS Laurentian) | Canada 30 m fire/harvest/insect/wind 1985–2025 (readme 2026-05-08; pre-1985 to 1965) | OGL-Canada (T2) | **V** (E273) | No | SEED, CAL (MVC-1) | Partial harvest missed; v1.1 adds Sentinel-2 filter for noisy defoliation (R6:215). |
| **NRCan NFD, StatCan 16-10-0017 & CanElevation** | Annual NRCan National Forestry DB (`open.canada.ca` + Zenodo, harvest/silv/fire/insects), monthly lumber (3.87M m³ May 2026), HRDEM/lidar | OGL-Canada / StatCan Open (T2) | **V/P** | Yes | SEED, DRV, VAL (MVC-1) | NFD ~14 mo lag (`nfdp.ccfm.org` self-signed SSL fails → mirror `open.canada.ca`); StatCan unadjusted; CanElevation patchy. |
| **CWFIS: NFDB & NBAC** (CFS) | Fire perimeters `1950s+`, NBAC 1972–2025 (2025 rel. 2026-05-13, 4–6 mo lag, C060) | OGL-Canada (T2) | **V/P** (C060) | Yes | CAL, DRV (MVC-1) | `NBAC` fits inside 24-mo monitor window (C060); CWFIS web pages intermittent (R6:219). |
| **BC VRI R1, RESULTS, Cutblocks & FTEN** (BC Gov) | Province photo-interpreted stand polygons (`VRI 2025 R1` live in BC Data Catalogue; 2024 stds 2025-10-28), silviculture `~1987+`, cutblocks `~1900+` | **OGL-BC** (T2) | **V/U** | Mixed | SEED, CAL, CON (MVC-1, M3) | Vintages `1960s–2020s` projected by VDYP (not remeasured, E259); enforce `IndigenousOcap` on Nations' tenures (E284). |
| **BC BEC Map & SIBEC** (BC Gov) | Biogeoclimatic zones/subzones/variants (`BEC`); site index by site series (`SIBEC`) | Separate `source_id`s: `BEC` OGL-BC (T2); `SIBEC` T3 (U) | **V/U** (BEC 200; SIBEC 404) | No | SEED, CAL (MVC-1, §14/FS-2) | Pin `BEC` version to `TIPSY`/`VDYP` expectation; `SIBEC` values are modelled estimates (OPEN-DATA-4). |
| **BC HBS, BCTS, IAM & CAM 2026, TSR/AAC, Plots, Mills & LidarBC** | **HBS** scale/billing (bulk query `[U]`), **BCTS** TSL auctions (FY24-25 4.62M m³, `≈190/yr`, C062; bulk CSV `[U]`), **Interior (IAM)** & **Coast (CAM 2026)** manuals + appraisal parameters, plots, primary mills layer, LidarBC | OGL-BC (T2; LidarBC & mills T3 pending OPEN-DATA-4) | **V/P/U** | Yes | CAL, DRV, CON (MVC-0/1) | IAM ≠ CAM (X4 §3.10); BCTS upset censors no-bids & ~30% single-bidder (C062); HBS bulk dump `[U: test portal export]`. |
| **Ontario FRI/eFRI, SPL Lidar, Mills & Crown Timber Charges** | FRI Term 2 (`2018–2028`), leaf-on SPL lidar (`25+ pts/m²`), processing-facilities layer, monthly Crown timber charges (annual Apr-1 min + residual-value stumpage + Forestry Futures & Forest Renewal Trust) | **OGL-ON-1.0** (T2) | **V** | Mixed | Regional SEED/CAL/VAL (M3+) | Multi-year T2 rollout mixes vintages; separate minimum, residual-value, and Trust components. |
| **Quebec SIEF (4e/current), Carte à jour & BMMB** | MRNF **SIEF** 4e & current écoforestier inventories (annual CKAN metadata; 4e/5e dates/LiDAR shift [U]), disturbance GeoPackage (11.9 GB), **BMMB** (`encheres.forets.gouv.qc.ca`, maintenance until Nov 30; share/terms [U]) | **CC BY 4.0** (T2, SIEF/Carte); BMMB [U] | **V/P** | Mixed | Regional SEED/CAL/VAL (M3+) | French schema; `bmmb.gouv.qc.ca` redirects to `encheres.forets.gouv.qc.ca/` (verify BMMB export/terms after maintenance). |
| **AB AVI & Dues; SK FRI/SFVI; MB Dues; NB/NS** | AB dues (`$8.26/m³` Jun 2026); MB dues; NB royalties; NS inventory & Registry of Buyers (2026) | OGL-AB (T2); NB/NS/MB T3 until verified; **SK SFVI `T4Banned`** | **V/P** | Mixed | Regional SEED/CAL/VAL (M3+) | SK `SFVI` restricted (`T4Banned`, F.2); NS Registry of Buyers is a rare full provincial buyer census. |

### E.6 Public growth, landscape, fire, and carbon models

| Model (Owner) | Scope | Access & Licence Tier | Status | Role in FrankenForestry & Gotchas |
|---|---|---|---|---|
| **FVS** (`SN, PN, WC, ORGANON OC/OP, ...`; USFS) | Individual-tree, distance-independent growth + FFE | GitHub `USDAForestService/ForestVegetationSimulator`; **US public domain (T1, `license.txt:3–7`, C009)**, third-party/`NVEL` unaudited (P3A OPEN-GROW-13) | **V** (C009) | Parity Oracle (GATE-GROW-ORACLE-01; posture ADR-DATA-08); `FVS-SN` weak on intensive loblolly; `FVS-BC/ON` unmaintained (E256). |
| **ORGANON & CONIFERS** (OSU / USFS PSW) | PNW Douglas-fir/mixed conifer; young-plantation competition | Free (T3 subprocess) | **U** | PNW growth comparison; watch drift vs FVS-embedded OC/OP (R6:252–253). |
| **PTAEDA4** (VT FMRC) | Intensive Southern loblolly plantation model | **Proprietary (~$295, `T4Banned`)** | **B** (E283) | Permanently excluded; replace with FIA-calibrated `M-FVS-SN` + published equations + 3-PG. |
| **3-PG / `r3PG` & iLand** | Process-based climate stand model (`r3PG`); individual landscape (`iLand`) | **GPL (T3 subprocess only)** | **U** | Climate-sensitivity truth-family member / comparison; never linked into Rust (E283). |
| **BC TIPSY 4.7, TASS & VDYP7/8** (BC Gov) | Managed (`TIPSY`, 2025-04-30) & natural (`VDYP7`, `bcgov/nr-vdyp`) yield | Free under ministry use policy (T3 subprocess) | **V** | BC M3 yield oracle consistent with VRI; software redistribution restricted (E283, R6:257). |
| **Artémis-2014 / Natura-2014** (MRNF QC) | Eastern boreal/mixedwood growth (`v4.3.0`, Capsis) | Free download, no explicit OSS licence (T3) | **V** | Reference only (M3+, R6:259). |
| **LANDIS-II, Cell2Fire, FlamMap/BehavePlus, FSim, Prometheus/W.I.S.E./FireSTARR** | Landscape succession & fire spread/probability | `LANDIS-II`/`Cell2Fire`/`W.I.S.E.`/`FireSTARR` (T3 subprocess until verified); `FSim` research-only; `Prometheus` **EOL** (2026-04) | **V/U** | Consume published `FSim/WRC` outputs (not binary); verify `Cell2Fire`/`W.I.S.E.`/`FireSTARR` licences before any M2+ use; `"SiMBOL"` **not found** (`R6:256, 260–264`). |
| **CBM-CFS3 / `libcbm`** (NRCan) | Canadian managed-forest carbon pools | Open source (T3 subprocess until licence pinned [U]) | **U** | Canadian carbon VAL reference (M3, R6:265). |

### E.7 Authoritative endpoint index

Deduplicated authoritative endpoints; admission records exact file/terms hashes under FMT-DATASRC-1. Unverified
`[U]` (verify at M0 mirror): state WARN portals (`mill_events.toml`), BCTS bulk CSV export, BC HBS bulk scale
dump. † = timeout/bot-blocked 2026-11-28.
- **USFS Inventory & Science:** FIA DataMart `https://apps.fs.usda.gov/fia/datamart/datamart.html` (SQLite
  `…/Databases/SQLite_FIADB_<ST>.zip`, TX 754.6 MB 200 OK) · FIADB-API `https://apps.fs.usda.gov/fiadb-api/`
  (`/fullreport`) · NSVB `https://doi.org/10.2737/WO-GTR-104` (200 OK) · TPO/NRUM
  `https://research.fs.usda.gov/programs/nrum` · NWOS
  `https://research.fs.usda.gov/products/dataandtools/national-woodland-owner-survey-dashboard` · Ownership17
  `https://www.fs.usda.gov/rds/archive/catalog/RDS-2020-0044` · RPA `https://research.fs.usda.gov/inventory/rpaa` ·
  TreeMap23 `https://doi.org/10.2737/RDS-2026-0038` · FPA-FOD
  `https://www.fs.usda.gov/rds/archive/catalog/RDS-2013-0009.6` · LCMS
  `https://data.fs.usda.gov/geodata/rastergateway/LCMS/` · RAVG
  `https://data.fs.usda.gov/geodata/rastergateway/ravg/index.php` · FVS
  `https://github.com/USDAForestService/ForestVegetationSimulator` · EDW Harvest
  `https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_TimberHarvest_01/MapServer` · ECOMAP07
  (`S_USA.EcomapSubsections`, 200 OK):
  `https://data.fs.usda.gov/geodata/edw/edw_resources/shp/S_USA.EcomapSubsections.zip`, meta
  `…/meta/S_USA.EcomapSubsections.xml`, REST layer 3
  `https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_EcomapSections_01/MapServer` · Cut&Sold
  `https://www.fs.usda.gov/managing-land/forest-management/reports` · RDA `https://www.fs.usda.gov/rds/archive/` ·
  NIDRM
  `https://fs.usda.gov/science-technology/data-tools-products/fhp-mapping-reporting/national-insect-disease-risk-and-hazard-mapping`.
- **Fire, Terrain, Climate, Soils, Wetlands & RS:** LF 2025 `https://www.landfire.gov/data/lf2025` · WRC
  `https://wildfirerisk.org/download/` · MTBS `https://www.mtbs.gov` · 3DEP
  `https://www.usgs.gov/3d-elevation-program/about-3dep-products-services`
  (AWS `https://registry.opendata.aws/usgs-lidar/`)
  · TIGER `https://www.census.gov/geographies/mapping-files/time-series/geo/tiger-line-file.html` · NTAD
  `https://geodata.bts.gov/` · NLCD `https://www.usgs.gov/centers/eros/science/annual-nlcd-data-access` † · 3DHP
  `https://www.usgs.gov/3d-hydrography-program/access-3dhp-data-products` · PAD-US
  `https://www.usgs.gov/programs/gap-analysis-project/pad-us-data-history` (`…/science/pad-us-data-download`) ·
  NCED `https://conservationeasement.us/downloads/` · NWI
  `https://www.fws.gov/program/national-wetlands-inventory/data-download` · ECOS
  `https://ecos.fws.gov/ecp/report/table/critical-habitat.html` · GEDI L4B
  `https://daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2299` · NISAR
  `https://nisar-docs.asf.alaska.edu/availability-overview/` · HLS `https://hls.gsfc.nasa.gov/hls-data` · NAIP
  `https://naip-usdaonline.hub.arcgis.com/`
  (USGS `…/usgs-eros-archive-aerial-photography-national-agriculture-imagery-program-naip`;
  AWS `https://registry.opendata.aws/naip/`) · Meta CHM
  `https://ai.meta.com/ai-for-good/datasets/canopy-height-maps/` · PRISM `https://prism.oregonstate.edu` · Daymet
  `https://daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2129` · USDM
  `https://droughtmonitor.unl.edu/DmData/DataDownload.aspx` · EIA Diesel
  `https://www.eia.gov/petroleum/gasdiesel/` · Storm Events `https://www.ncei.noaa.gov/stormevents/` · HURDAT2
  `https://www.nhc.noaa.gov/data/` · FIRMS `https://firms.modaps.eosdis.nasa.gov` · SSURGO
  `https://www.nrcs.usda.gov/resources/data-and-reports/soil-survey-geographic-database-ssurgo` † · SDA
  `https://sdmdataaccess.nrcs.usda.gov`.
- **US States, Markets, Trade, Carbon & SEC:** TTPT
  `https://tfsweb.tamu.edu/forest-land/forest-industry-economics/timber-price-trends/` · TFS Harvest
  `https://tfsweb.tamu.edu/harvest-trends/` · TX/LA tax `https://comptroller.texas.gov/taxes/property-tax/`,
  `https://www.latax.state.la.us/` · LDAF `https://www.ldaf.la.gov/land/forestry/forestry-reports` · WA DNR results
  `https://dnr.wa.gov/product-sales-and-leasing/timber-sales/timber-auction-packets/timber-auction-results`, FPARS
  `https://dnr.wa.gov/forest-practices/providing-gis-data-forest-practices-activities-throughout-washington`, WA DOR
  `https://dor.wa.gov/taxes-rates/other-taxes/forest-tax/stumpage-value-determination-tables` · BLM W-OR
  `https://www.blm.gov/programs/natural-resources/forestry-and-woodlands/timber-sales/western-oregon` · ODF FERNS
  `https://gis.odf.oregon.gov/ags1/rest/services/Public/FERNSNotifications/MapServer` · BBER OR
  `https://bber.umt.edu/FIR/HarvestOR.aspx` · CDTFA
  `https://cdtfa.ca.gov/taxes-and-fees/timber-yield-tax/harvest-value-and-statistics.htm` · State stumpage: MN
  `https://www.dnr.state.mn.us/forestry/timbersales/stumpage.html`, NY
  `https://dec.ny.gov/nature/forests-trees/forest-products-utilization/selling-forest-products`, NH
  `https://www.revenue.nh.gov/taxes-glance/timber-tax/average-stumpage-value-information`, MI
  `https://www2.dnr.state.mi.us/ftp/forestry/tsreports/StumpagePriceReports/`, WI
  `https://dnr.wisconsin.gov/topic/ForestLandowners/taxRates.html`, ME
  `https://www.maine.gov/dacf/mfs/publications/annual_reports.html`, PA
  `https://extension.psu.edu/forests-and-wildlife/forestry-business-and-economics/timber-market-report`, OH
  `https://woodlandstewards.osu.edu/ohio-timber-price-report` (T4 TMS example:
  `https://www.uaex.uada.edu/environment-nature/forestry/timber-price-report.aspx`) · Census NRC
  `https://www.census.gov/construction/nrc/`, BPS `https://www.census.gov/construction/bps/` (200 OK), CBP
  `https://www.census.gov/programs-surveys/cbp/technical-documentation/methodology.html`, AIES
  `https://www.census.gov/aies` · FRED `HOUST`/`PERMIT` `https://fred.stlouisfed.org/series/HOUST` † · BLS PPI
  `https://data.bls.gov/timeseries/WPU0811` (`WPU085`, `WPU0911` 200 OK; terms
  `https://www.bls.gov/opub/copyright-information.htm`; cuts
  `https://www.bls.gov/ppi/notices/2025/bls-to-discontinue-selected-ppis.htm` †) · NASS API
  `https://quickstats.nass.usda.gov/api` (200 OK) · EIA Biomass `https://www.eia.gov/biofuels/biomass/` · USITC
  `https://www.usitc.gov/applications/dataweb/faqs` † · FR AR7/§232
  `https://www.federalregister.gov/api/v1/documents/2026-21286.json`, `…/2026-21296.txt`, `…/2026-00327.html` ·
  GHGRP
  `https://www.federalregister.gov/documents/2025/09/16/2025-17923/reconsideration-of-the-greenhouse-gas-reporting-program`
  · Roadless
  `https://www.federalregister.gov/documents/2026/08/20/2026-16965/special-areas-roadless-area-conservation`
  · SEC EDGAR `https://www.sec.gov/search-filings/edgar-search-assistance/accessing-edgar-data` (verified 2026-11-28
  via `data.sec.gov/submissions/CIK*.json`: `WY` `0000106535`, combined parent `RYN` `0000052827` + OP co-filer
  `Rayonier, L.P.` `0001806931` Q3-26 10-Q `0000052827-26-000106` filed `2026-11-06`, historical `PCH` `0001338749`)
  · CARB `https://ww2.arb.ca.gov/our-work/programs/compliance-offset-program/arb-offset-credit-issuance` · CAR v5.1
  `https://climateactionreserve.org/wp-content/uploads/2023/07/Final_Forest_Protocol_V5.1_7.14.2023.pdf` · Verra
  `https://verra.org/verra-registry-transition/` · FSC `https://connect.fsc.org/fsc-public-certificate-search` ·
  BT23 `https://bioenergykdf.ornl.gov/bt23-forestry-download`.
- **Canada (Federal & Provincial):** OGL-Canada `https://open.canada.ca/en/open-government-licence-canada/` · NFI
  `https://nfi.nfis.org` (access `…/en/datarequest`, photo-plot
  `https://open.canada.ca/data/en/dataset/6433173f-bca8-44e6-be8e-3e8a19d3c299`) · NRCan NFD
  `https://open.canada.ca/data/en/dataset/011ff922-fb26-4edc-9474-f10acf410dbc` (200 OK) · SCANFI
  `https://open.canada.ca/data/en/dataset/18e6a919-53fd-41ce-b4e2-44a9707c52dc` · CanLaD v1.1
  `https://download-telecharger.services.geo.ca/pub/nrcan_rncan/Forests_Foret/canlad_including_insect_defoliation/v1.1/_readme.txt`
  · NTEMS `https://opendata.nfis.org/mapserver/nfis-change_eng.html` † · CanElevation
  `https://open.canada.ca/data/en/dataset/7069387e-9986-4297-9f55-0288e9676947` · StatCan lumber
  `https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=1610001701` · BC VRI 2025
  `https://catalogue.data.gov.bc.ca/dataset/vri-2025-forest-vegetation-composite-rank-1-layer-r1-` (CKAN 200 OK),
  BEC `…/bec-map`, RESULTS `…/results-openings-svw` (CKAN 200 OK), mills `…/67daf53d-e3bb-45ee-9121-8aa1193b7492`,
  HBS
  `https://www2.gov.bc.ca/gov/content/industry/forestry/competitive-forest-industry/timber-pricing/harvest-billing-system`,
  BCTS `https://www2.gov.bc.ca/gov/content/industry/forestry/bc-timber-sales`, IAM 2026
  `https://www2.gov.bc.ca/assets/gov/farming-natural-resources-and-industry/forestry/timber-pricing/interior-timber-pricing/interior-appraisal-manual/iam_2026_master_b.pdf`,
  CAM
  `https://www2.gov.bc.ca/gov/content/industry/forestry/competitive-forest-industry/timber-pricing/coast-timber-pricing/coast-appraisal-manual-and-amendments`
  (200 OK), LidarBC `https://www2.gov.bc.ca/gov/content/data/geographic-data-services/topographic-data/lidarbc`,
  TIPSY/VDYP
  `https://www2.gov.bc.ca/gov/content/industry/forestry/managing-our-forest-resources/forest-inventory/field-forms-and-software/software-download`
  · AB AVI `https://open.canada.ca/data/dataset/64b0e73a-da5f-4f7f-bca1-b656b6e86c94`, dues
  `https://www.alberta.ca/timber-dues-rates-coniferous-pulpwood-and-roundwood` · ON FRI T2
  `https://data.ontario.ca/dataset/forest-resource-inventory-term-2-t2-2018-2028`, GeoHub
  `https://geohub.lio.gov.on.ca/search?q=Forest%20Resources%20Inventory`, SPL lidar
  `https://data.ontario.ca/dataset/forest-resources-inventory-leaf-on-lidar`, mills
  `https://data.ontario.ca/dataset/forest-resource-processing-facilities`, charges
  `https://data.ontario.ca/dataset/crown-timber-charges-for-forestry-companies` · QC SIEF 4e
  `https://www.donneesquebec.ca/recherche/dataset/resultats-d-inventaire-et-carte-ecoforestiere_4eme`, current
  `…/resultats-d-inventaire-et-carte-ecoforestiere`, Carte `…/carte-ecoforestiere-avec-perturbations`, BMMB
  `https://encheres.forets.gouv.qc.ca/` (redirect 200 OK), Artémis
  `https://donneesquebec.ca/recherche/showcase/simulateur-de-croissance-forestiere-artemis-2014` · NB royalties
  `https://www.gnb.ca/en/topic/environment-resources/forestry-conservation/forest-products/timber-royalty-rates-25-26.html`
  · NS inventory `https://novascotia.ca/natr/forestry/gis/forest-inventory.asp`, buyers
  `https://novascotia.ca/natr/forestry/registry/docs/registry-of-buyers-annual-report-2026.pdf`.

---

## Appendix F · Licensing and confidentiality register

### F.1 Software, crate, model, and standard licence register

§30.6–30.7 own suite licence pins, rider bytes and release checks (C094).

| Component / Group | Version / Pin | Verified Licence (FACT unless [U]) | Posture & Boundary Rule | Open / Anchor |
|---|---|---|---|---|
| **Models** (FVS, `r3PG`, `iLand`, `rFIA`, `FIESTA`, TIPSY, Artémis, PTAEDA4, FSim) | FVS tag `2027.1.1` / `5315d09e` (C009); others App. E.2/E.6 | App. E rows; FVS third-party carve-out `license.txt:14–20` (C009); GPL-2/GPL-3 (E283) | Oracle or T3 subprocess/IPC only, never linked, SBOM entry mandatory (ADR-DATA-08, FFOREST-REF-264); lifted `M-FVS-SN` equations carry provenance headers (§14); PTAEDA4 `T4Banned`; FSim binary never ingested | C009–C010, E283, R6:53, 255, 259, 261, 262, R6 §4 #12, P3A OPEN-GROW-13 |
| **HiGHS** | test oracle | MIT (`LICENSE.txt` verified 2026-11-28) | External test-only Oracle, never linked (ADJ X3 #1) | ADJ X3 #1 |
| **CAR Protocol v5.1 & industry standards (NDS/AWPA/APA/TAPPI)** | CAR: App. E.4 (C098) | Copyrighted protocol/standards documents (E282, C098) | CAR T3 equations/facts only, no PDF redistribution; NDS/AWPA/APA/TAPPI excluded until OPEN-CARD-STD. | C098, OPEN-CARD-STD |

**FMT-ORALIC-1.** BD-106 puts source terms and owner/counsel decisions in `docs/delivery/OPEN-GROW-13.md`
and `docs/delivery/OPEN-SUB-RIDER.md`: rationale plus the decision block below; at Pending/Hold the OPEN
defaults apply. BD-153 joins `source_rev` in `docs/delivery/fvs-linux-build.toml`. Offline FMT-ORACLE-1 binds
the build (§35.2). Valid scoped metadata can pass; unmatched pin → 526/6, protected raw payload → 264/7.
G-RIDER stays on 269/7.

```toml
# FMT-ORALIC-1, §30.6 TOML. Decision block of each docs/delivery/OPEN-*.md (BD-106):
open_id = "OPEN-GROW-13"          # string
owner = "…"                       # string: deciding principal (owner or counsel)
due = "M0"                        # string: milestone or YYYY-MM-DD
decision = "Pending"              # Pending | Hold | Cleared
scope = "…"                       # string: components and uses covered
evidence_sha256 = "…"             # string: 64 lowercase hex, SHA-256 of the cited terms or opinion bytes
# docs/delivery/oracle-sbom.toml (BD-106):
[[component]]
name = "FVS"                      # string
version = "2027.1.1"              # string
source_rev = "5315d09e…"          # string: full source commit, the join key
terms_sha256 = "…"                # string: 64 lowercase hex
disposition = "held"              # held | cleared: held until its OPEN decision is Cleared
# docs/delivery/fvs-linux-build.toml (BD-153):
[[build]]
source_rev = "5315d09e…"          # string: an oracle-sbom.toml source_rev
recipe_sha256 = "…"               # string: 64 lowercase hex, build recipe bytes
image_sha256 = "…"                # string: 64 lowercase hex, build image bytes
binary_sha256 = "…"               # string: 64 lowercase hex, produced binary bytes
```

### F.2 Data licence tier matrix and NOTICE requirements

App. E.1 rules assign tiers; G-DATA-LIC/GATE-DATA-01 enforce them (evaluate T3 per source inside T2+T3 unions).

| Tier | Families (App. E.2–E.6) | Redistribution & Export | Control |
|---|---|---|---|
| **`T1PublicDomain`** | US federal (17 U.S.C. § 105), CC0 | Verbatim under `Label` guards (§28.11, §33.5: no FIA de-fuzz/TPO inversion); retain citation. | Pin `source_id`, `vintage_tag`, `content_sha256`, `terms_sha256` (G-DATA-CONF). |
| **`T2OpenAttribution`** | CC BY 4.0, OGL-CA/BC/AB/ON, StatCan, Copernicus | Export **only** with FMT-NOTICE-1 across `LicenceSet` (source, licence, changes; excludes PII/endorsement/logos, E279). | Missing/stale `notice_bundle_sha256` → 253 (exit 7); Copernicus notice (E.3); LidarBC/SIBEC on OPEN-DATA-4. |
| **`T3IsolatedOrFactsOnly`** | State PDFs, unverified grids, EDGAR/SEDAR+, protocols, parcels, isolated models/oracle | No raw T3 PDF/grid/bulk/copyleft export (264); derived numeric `Claim`s & anonymized analogs only (`max_verbatim_bytes` capped). | `SubprocessOnly` / `FactsOnlyNoRawExport` / `OracleLaneTransferred`; SEC UA/rate limits (E.4). |
| **`T4Banned`** | Paid, TMS-republished, OSM ODbL, Earth Engine without a commercial project, CME, PTAEDA4, SK SFVI | `PublicCore`: **zero ingest, fitting or redistribution.** `TenantOverlay`: only the entitled `AllowedUse`s, tenant-isolated, never in a public build. | 251 in the public core and 274 for overlay scope (exit 7); GATE-DATA-01 negatives. |

### F.3 Confidentiality lattice and statutory/commercial walls

P4 §28.11 owns the three-axis `Label` lattice, `AccessEvent` and walls (G-MNPI, G-PUBAUTH, G-BASKET, G-COI-ALLOC,
G-COI-RPT).
§33.5–§33.6 enforce domain guards (FACT, read at Cornell LII 2026-11-28; OPEN-DATA-5 snapshots the official text).
[7 U.S.C. § 2276(a)(1)–(2)](https://www.law.cornell.edu/uscode/text/7/2276) are the prohibitions: no use for a
purpose other than developing or reporting aggregate data, and no public disclosure unless transformed into a
statistical form. § 2276(d)(10) brings FIA into scope by listing section 3(e) of the Forest and Rangeland Renewable
Resources Research Act of 1978, [16 U.S.C. § 1642(e)](https://www.law.cornell.edu/uscode/text/16/1642) ("Forest
inventory and analysis"). Indigenous OCAP (`ReferenceOnly` default, 410): P3C §23.3. Sealed gym (`fforest-sealer`,
601/618): P4 §27.7.

### F.4 Compliance verification matrix

**§33.5–33.6 & §33.10** own GATE-DATA-01..04 and refusals 251..276, 553. P4 §28.11/§28.16 owns GATE-LEAK-01.
`xtask check-deny` (BD-014) verifies the dependency graph from `Cargo.lock` and `deny.toml` (cargo-deny is not run); `xtask check-licences` verifies G-RIDER (P5A §30.7, 518/8, 269/7).

```PART-REGISTERS
FMT-ORALIC-1 | Oracle source SBOM, licence decision metadata and matched build receipt | App. F.1
ADR-DATA-01 | Four-tier licence firewall (T1–T4) with per-source obligations, NOTICE export guard and T4 as public-core policy with entitled tenant overlays | §33.3
ADR-DATA-02 | East TX TTPT + TX FIA as sole primary Southern anchor; LA LDAF VAL-only with Redacted cells | §33.3
ADR-DATA-03 | Per-domain calibration with release-epoch clustering; no cross-region pooling; P2 §10 owns power | §33.3
ADR-DATA-04 | Mandatory M0 Week-1 mirroring of at-risk federal series and hashed first-publication snapshots | §33.3
ADR-DATA-05 | Strict 7 U.S.C. § 2276 FIA de-fuzzing ban, parcel PII stripping, and analog non-attribution | §33.3
ADR-DATA-06 | Per-product EvidenceMethod and lineage typing; coverage-masked NotObservable absence handling | §33.3
ADR-DATA-07 | Oracle-lane Landbase by Month 3 (Transferred); 3DEP DEM in MVC-0; fforest-geo & CHM/lidar off M0 | §33.3
ADR-DATA-08 | FVS (US public domain) offline Linux subprocess Oracle; M-FVS-SN Rust lift is primary truth member | §33.3
ADR-DATA-09 | ImportQuarantineRegion with zero-drop reporting, dialects.toml, and Untrusted<String> | §33.3
ADR-DATA-10 | Zero silent stand-ins on missing/corrupted files and synthetic: true real-gate disqualification | §33.3
INV-DATA-1 | Monotone join-semilattice taint for LicenceSet (per-source obligations, intersected uses) and Label (P4 §28.11) | §33.5
INV-DATA-2 | No FIA PLT_CN-to-pixel/lidar/parcel join in exports; parcel PII stripped + residual scan pre-staging | §33.5
INV-DATA-3 | Mandatory FMT-NOTICE-1 attribution on T2 exports and terms_sha256 on every ingest | §33.5
INV-DATA-4 | Coverage gaps emit NotObservable/Redacted (never 0); only direct, design-based or same-quantity retrieval evidence emits Measured; shared lineage counts once | §33.5
INV-DATA-5 | Explicit single EVALID per FIADB query and immutable OutcomeVintageRule snapshots | §33.5
INV-DATA-6 | Missing or hash-mismatched mirror files refuse (267 / P2 218); synthetic: true ineligible for real gates | §33.5
INV-DATA-7 | Selection-sealed holdouts and seeds under fforest-sealer; public data integrity-pinned, not secret (INV-P1) | §33.5
INV-DATA-8 | Zero silent row drops (conservation identity) in quarantine and Untrusted<String> wrapping of imported prose | §33.5
INV-DATA-9 | Mirror root, exchange/, and resolver snapshots written only by fforest-mirror; agents stage to staging/ (INV-P4) | §33.5
G-DATA-LIC | Blocks T4Banned public-core ingest, unentitled overlay use, T3 copyleft linking/raw export, and unattributed T2 export | §33.5
G-DATA-CONF | Blocks FIA de-fuzzing/TPO inversion (252), parcel PII (265), real-entity/Nation labels (266), untokened OCAP (P3C 410) | §33.5
G-DATA-ABS | Blocks coercing unflown IDS, GEDI >51.6°N, missing forprod, or LDAF * cells to zero | §33.5
G-DATA-OBS | Blocks treating TreeMap pixels or model-based products (FSim, NIDRM, VDYP, GEDI L4A/L4B) as Measured truth, or shared-lineage products as independent | §33.5
G-DATA-VINT | Blocks cross-EVALID tree-row summing (257), unpinned resolution/fit snapshots (258), and vintage conflicts (270) | §33.5
G-DATA-SYNTH | Blocks synthetic: true corpora or oracle-lane Landbases from real-data or certification gates | §33.5
G-DATA-QUAR | Blocks unregistered dialects (260), non-zero quarantine row drops, and conservation breaks (261) | §33.5
FFOREST-REF-251 | BannedSourceT4 (exit 7): T4 paid, TMS-tainted, ODbL, uncommercial Earth Engine, or SK SFVI source rejected from the public core | §33.6
FFOREST-REF-252 | StatutoryConfidentialityJoin (exit 7): 7 U.S.C. § 2276 FIA de-fuzz, TPO inversion, or NWOS disclosure | §33.6
FFOREST-REF-253 | MissingAttributionOrTermsHash (exit 7): T2 export without NOTICE or missing terms_sha256 | §33.6
FFOREST-REF-254 | AbsenceCoercedToZero (exit 3): missing coverage or redacted cell coerced to numeric zero | §33.6
FFOREST-REF-255 | SinglePixelImputationClaim (exit 3): single 30 m TreeMap pixel treated as observed truth | §33.6
FFOREST-REF-256 | ModelPriorAsObservation (exit 3): model-based, imputed or simulated product promoted to Measured claim | §33.6
FFOREST-REF-257 | FiaEvalidAggregationError (exit 3): FIADB query without EVALID or summing across EVALIDs | §33.6
FFOREST-REF-258 | SnapshotUnpinned (exit 6): unpinned snapshot_sha256, incompatible FiaPairCorpus/GRM volume-edition join (absorbs P2 227, P3A 713), or Week-1 release ≠ admitted vintage_tag | §33.6
FFOREST-REF-259 | SyntheticFixtureInRealGate (exit 8): synthetic: true or Transferred Landbase in real gate | §33.6
FFOREST-REF-260 | UnregisteredDialect (exit 3): inbound file lacks row in registries/dialects.toml | §33.6
FFOREST-REF-261 | QuarantineRowDrop (exit 8): quarantine dropped rows or violated row-conservation identity; unit/log-rule pooling is P2 105/106 | §33.6
FFOREST-REF-262 | CrossDomainCalibrationPool (exit 3): calibration pools streams across distinct regions | §33.6
FFOREST-REF-263 | Retired: UnderpoweredCalibrationClaim → P2 §10.8 FFOREST-REF-226 LanePowerInsufficient (exit 3) | §33.6
FFOREST-REF-264 | T3BoundaryBreach (exit 7): in-process GPL/TIPSY link or raw copyrighted T3 export | §33.6
FFOREST-REF-265 | ParcelPiiUnstripped (exit 7): parcel owner name or mailing-address token detected after quarantine | §33.6
FFOREST-REF-266 | RealEntityAttribution (exit 7): synthetic artifact or AnalogMillUniverse names real company or Nation (absorbs retired P3C 411) | §33.6
FFOREST-REF-267 | MissingRegisteredArtifact (exit 8): mirrored file or corpus member absent from CAS (blocks stand-in; replaces 551) | §33.6
FFOREST-REF-268 | ResolverEndpointUnavailable (exit 5): scheduled resolver fetch failed or exceeded retry budget (replaces 554) | §33.6
FFOREST-REF-269 | RiderConditionUnmet (exit 7): release omits/alters LICENSE:12–62 or targets off distribution_targets.toml (P5A G-RIDER) | §33.6
FFOREST-REF-270 | VintageRevisionConflict (exit 6): retroactive source revision conflicts with bound OutcomeVintageRule | §33.6
FFOREST-REF-271 | MillUniverseNotConserved (exit 8): analog receipts miss TPO receipts by > 0.1%, county frame exceeds CBP, or fringe mass is lost (§33.8) | §33.6
FFOREST-REF-272 | MillEventMalformed (exit 8): registries/mill_events.toml unknown key, bad date/shifts, missing hash, or conflict | §33.6
FFOREST-REF-273 | NonIndependentConfirmation (exit 3): products with intersecting lineage counted as independent confirmation | §33.6
FFOREST-REF-274 | EntitlementScopeViolation (exit 7): tenant-overlay use outside a valid entitlement, or overlay bytes in a public build | §33.6
FFOREST-REF-275 | SourceRevoked (exit 7): input closure holds a KILL-DATA-03 tombstoned source or digest | §33.6
FFOREST-REF-276 | ConflictingSourceObligation (exit 7): LicenceSet join of unequal obligations for one source id | §33.6
FFOREST-REF-551 | Retired: MissingRegisteredArtifact → FFOREST-REF-267 (exit 8) | §33.6
FFOREST-REF-552 | Retired: ArtifactDigestMismatch → P2 §12.5 FFOREST-REF-218 DigestMismatch (exit 8) | §33.6
FFOREST-REF-553 | OracleLanePreprocessorFailure (exit 5): Month 0–2 external GIS oracle, FVS or pinned sqlite3 subprocess failure | §33.6
FFOREST-REF-554 | Retired: ResolverEndpointUnavailable → FFOREST-REF-268 (exit 5) | §33.6
GATE-DATA-01 | Security: CI compliance gate: T1–T4 firewall, PII/de-fuzz, NOTICE, conservation, and planted negative controls (M0) | §33.10
GATE-DATA-02 | Discipline: M0 Week-1 federal mirror completeness by fforest-mirror, terms_sha256, and perturbation checks (M0) | §33.10
GATE-DATA-03 | Discipline: MVC-0 zero-drop quarantine, EVALID, AnalogMillUniverse conservation (271), consumer sources, month-3 oracle Landbase (M0/M1) | §33.10
GATE-DATA-04 | Discipline: supply-side resolution gate: cadence capture, first-pub snapshots, external anchor, 0 cross-domain pools (M2; M4 re-checks it inside GATE-LIVE-01's M4 report) | §33.10
KILL-DATA-01 | §33.10 wedge eligibility loss → its registered geographic or price fallback | §33.10
KILL-DATA-02 | §33.10 halt/staleness → freeze vintage, cap claims | §33.10
KILL-DATA-03 | §33.10 revoke/quarantine and rebuild eligible closure | §33.10
BET-DATA-1 | MVC-0 grounds Analog-SabinePine-01 with zero T4 taint and M0 unblocked by pure-Rust GIS (M1) | §33.10
BET-DATA-2 | Pooled FIA panels and WA DNR/BCTS (~290/yr) power 24-mo skill while TTPT stays honest descriptive (M2/M4) | §33.10
OPEN-DATA-1 | FIA counts. Default KILL-DATA-01, East TX then pooled Gulf if TX fails (M0 Wk3) | §33.11
OPEN-DATA-2 | Retired: FVS T1 (C009). Default Oracle-only (ADR-DATA-08, OPEN-GROW-13 at M0) | §33.11
OPEN-DATA-3 | Alias of OPEN-MKT-2 (§19.14). Default: see OPEN-MKT-2 | §33.11
OPEN-DATA-4 | Source checks. Default prior pins and M0 GHGRP, hold LidarBC/SIBEC and BC mills (M2) | §33.11
OPEN-DATA-5 | Official snapshot of 7 U.S.C. § 2276(a), (d)(10) and 16 U.S.C. § 1642(e). Default enforce FiaTpoProtected unconditionally (M0 Wk2) | §33.11
OPEN-DATA-6 | TTPT and auction sources. Default stumpage-only TTPT and ≈290 auctions/yr (M0 Wk3) | §33.11
OPEN-DATA-7 | OR/WA FIA lag and ICC. Default strict Gulf/SE pool with conservative deff (M0 Wk4/M1) | §33.11
OPEN-DATA-8 | MVC-2 metrology. Default L3 on public MVC-0/1 (M2) | §33.11
OPEN-DATA-9 | Network-egress confinement for sealed confirmation sessions (§27/§28 Lead, M1; default: no egress) | §33.11
OPEN-DATA-10 | Mill anonymisation. Default [0.85, 0.98] ∪ [1.02, 1.15] and 0.1% tolerance (M1) | §33.11
FMT-DATASRC-1 | Persisted DataSourceRecord, LicenceSet, MirrorReceipt, PromoteReceipt (P5A §30.5) and quarantine output (QuarantineReport, EmittedRow) schema in fforest-core::data_contract | §33.4
FMT-CORPUS-1 | Persisted ValidationCorpusManifest schema with synthetic bit, LicenceSet, notice_bundle_sha256 and pair-corpus roots | §33.4
FMT-DATATOMB-1 | KILL-DATA-03 tombstone journal (mirror/tombstones.ndjson) | §33.10
FMT-NOTICE-1 | Machine-generated per-export attribution NOTICE bundle for T2OpenAttribution sources | §33.4
FMT-DIALECT-1 | registries/dialects.toml column-to-Qty unit, basis, support, CRS, timezone, absence and suppression contract | §33.4
FMT-MILLEVT-1 | registries/mill_events.toml dated mill opening/closure/curtailment rows with primary-doc sha256 | §33.8
FMT-MILLU-1 | AnalogMillUniverse synthesized mill-universe crossing in fforest-core::data_contract | §33.8
FMT-RESOLVER-1 | Resolver stream, domain, cluster, basis, vintage, cadence and lag registry | §33.7
FMT-MIRROR-ID-1 | Mirror contact identity by publisher | §33.7
FMT-COVMASK-1 | Coverage mask: covered polygons of a source product in its native CRS | §33.4
FMT-MIRROR-WEEK1-1 | Week-1 requested source pins; capture receipts in FMT-DATASRC-1 | §33.8
FMT-PRESALE-1 | Pre-sale package classification manifest and header patterns for the KILL-FCST-2 audit | §33.8
```
