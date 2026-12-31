# fforest-ingest contract

Status: active M0 firewall core, mirror engine, EVALID-pinned FIADB reader, analog mill builder, MVC-0 corpus compiler, continuous `KILL-DATA-03` revocation guard, and offline `BD-130` oracle-lane Landbase producer (`FMT-LBSRC-1` + `compile::oracle` + `landbase compile` leaf) (`BD-093`, `BD-094`, `BD-095`, `BD-096`, `BD-097`, `BD-098`, `BD-100`, `BD-105`, `BD-107`, `BD-112`, `BD-130` partial, plus `BD-091` single-leaf binary dispatcher; `fsqlite = "=0.5.1"` lock admission remains open on `BD-091`, owner contact rows remain unset on `BD-098`, real FIADB SQLite mirrors remain pending on `BD-099`, `B3D-WP-03-43`/`-71` remain open on `BD-105`, owner counsel terms records remain pending on `BD-112`, and lab-runner `FF-ORA-GDAL`/`FF-ORA-PROJ` binary pins + `oracle_kat_basket.lb1` remain pending on `BD-130`). Version: 0.0.0. Determinism: pure P-8 canonical JSON output and deterministic BLAKE3/SHA-256 digests; wall-clock and monotonic reads confined strictly to `fforest-ingest::clock`.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): mirrors, licence tiers, FMT-NOTICE-1 attribution generation, confidentiality/PII/OCAP guards, coverage-mask evaluation, FMT-DIALECT-1 quarantine (`ImportQuarantineRegion`) → Landbase/corpora; bin `fforest-ingest` runs one data leaf per call and emits one P-8 `IngestLeafResult` line. Layer: V ingest (asupersync-free) (§31.5). Closure: ingest. Unlocked at M0.

## Ownership and exclusions

- Owns `ImportQuarantineRegion` (`fforest-ingest::quarantine`), which is never defined or re-exported in any `main`-workspace crate.
- Owns ingest-side FMT-DIALECT-1 reader (`fforest-ingest::dialects`), `BD-098` mirror capture engine, Week-1 admission, `FMT-MIRROR-ID-1` contact decoder, offline perturbation verifier, and `FMT-CAS-1` file store (`fforest-ingest::mirror::{cas,identity,perturb}`, framed strictly through S0 `fforest-core::cas`), confidentiality/de-fuzz/TPO-inversion/residual-scan/OCAP guards (`fforest-ingest::confidentiality`), WKT even-odd coverage-mask evaluator (`fforest-ingest::compile::mask`), and FMT-NOTICE-1 writer (`fforest-ingest::licence::notice::notice_leaf`).
- Confines wall-clock and monotonic clock reads (`std::time::{SystemTime,Instant}::now`) strictly to `fforest-ingest::clock` (INV-CX-1).
- Confines subprocess spawning (`curl`, `bsdtar`, and external oracle recipes) strictly to `fforest-ingest::{mirror,quarantine,compile}` (INV-CX-1).
- Confines future `fsqlite` reads strictly to `fforest-ingest::sources` (no `fsqlite` types leak into sibling modules or `main`).
- Excludes `asupersync`, `fforest-ledger`, `fforest-runtime`, and all `main` crates outside S0/K0 (`fforest-core`, `fforest-landbase`, transitive `fforest-claim`). Never selects held-out draws (INV-DATA-7).

### Protected FIA due-slot roster freeze and outcome matching (BD-560)

`fia_roster` (Layer V, `B3D-WP-08-73`, `B3D-WP-08-77`, `B3D-WP-08-78`, `B3D-WP-08-79`, `B3D-LEAD-13`)
derives `K_slot = derive_key("FFOREST-INGEST-KEY-1/fia-slot", secret)` and `slot = derive_key("FFOREST-FIASLOT-1", K_slot || PLOT.CN)`
inside ingest so raw `PLOT.CN` and the 32-byte ingest secret never leave ingest or appear in CAS,
snapshots, or logs. `freeze_roster` checks `FiadbPin` (`258`), witnessed `/rotation/<Y>` (`Pending`
when missing/unwitnessed/ambiguous, `258` on wrong state or rotation), selects distinct
`PLOT_STATUS_CD = 1` plots sorted ascending by raw `slot` bytes, stages `<frame>/roster/<Y>` with
`witness: null`, reports GA (any nonempty) vs AL/SC/VA (`>= 300`) qualification, promotes only under
`fforest-mirror` (`330` for agents), and matches first-publication `PREV_PLT_CN` into sorted
`FiaSlotOutcome` snapshots (`<frame>/outcome/<Y>`).

## Public types and formats

- Exchanges frozen S0/K0 formats (`INV-SUB-1`): `FMT-DATASRC-1` (`DataSourceRecord`, `SourceRow`, `MirrorReceipt`, `QuarantineReport`, `EmittedRow`, `EmittedCell`, `RowState`, `IngestLeafResult`), `FMT-CORPUS-1` (`ValidationCorpusManifest`), `FMT-COVMASK-1` (`CoverageMask`), `FMT-NOTICE-1` (`NoticeBundle`, `NoticeLine`), `FMT-DIALECT-1` (`registries/dialects.toml`), `FMT-MILLU-1` (`AnalogMillUniverse`, `AnalogMillNode`, `AnalogFringe`, `AnalogMillEvent`, `MillJurisdiction`), `FMT-MILLKEY-1` (`MillRankKey`), `FMT-MILLEVT-1`, `FMT-LBSRC-1` (`compile::lbsrc`), `FMT-LB-1` (`compile::oracle`), `FMT-ORACLE-1` (`OracleCaptureRecord`), and `FMT-CAS-1` (4 MiB raw leaves, fanout-16 BLAKE3 nodes).
- Public modules: `bin_dispatch` (`LeafFn`, `main_with`, `staging_dir`), `clock` (`host_micros`, `host_now`, `mirror_bounds`, `MonotonicTick`), `compile` (`mask::inside`, `apply_mask`, `check_absence`, `verify_mask_binding`, `corpus::{CorpusSpec,CorpusSourceInput,CorpusBuildCtx,CorpusBuildReport,CorpusAuditFlags,CorpusAuditReport,build_corpus,build_mvc0,audit_corpus,audit_corpus_bytes,require_real,verify_corpus_notice,verify_promoted_root,corpus_id_for,parse_corpus_root_arg,is_chm_or_lidar_source,list_promoted_landbase_roots}`, `mill_events::{MillEventRow,MillEventSourceKind,MirroredDocIndex,decode_mill_events_toml,load,resolve_event,verify_all_mirrored,date_start_utc,date_next_day_utc}`, `mills::{UniverseSpec,MillInputs,MillAudit,MillAuditGroup,AgentAuditSummary,StagingDisposition,build_universe,build_universe_with_audit,stage_universe,read_mill_key,read_mill_key_from,map_naics_2022,allocate_largest_remainder,draw_split_band,within_conservation_tolerance,verify_partition_conservation,compute_hhi_bounds,scope_digest,encode_mill_rank_key,decode_mill_rank_key}`, plus S0 `obs_guard` re-exports), `confidentiality` (`JoinSpec`, `JoinKeyKind`, `check_join`, `TpoKeyedOutput`, `TpoValueOrigin`, `PublishedTpoCells`, `check_tpo_inversion`, `Dictionary`, `DictClass`, `ScanResult`, `load_dictionary`, `parse_dictionary`, `normalize_tokens`, `scan`, `check_undeclared_fields`, `scan_emitted_parcel_residue`, `check_synthetic_names`, `SovereignReceipt`, `check_sovereign`, `check_markers`, `scan_leaf`, `scan_leaf_with`), `dialects` (`DialectRegistry`, `DialectRow`, `DialectColumn`, `ColumnRole`, `QtyColumnSpec`, `ContainerKind`, `CellEncoding`, `SupportTag`, `load`, `load_with_units`, `parse_bytes`, `bind`, `check_qty_pool_compatibility`, `sqlite_literal::{SqliteLiteral,encode_rfc4180_field,format_sqlite_literal_csv,frame_sqlite_literal_field,parse_rfc4180_csv,parse_sqlite_literal,reframe_sqlite_literal_csv_fsql02,sqlite_literal_cell_reader,unquote_rfc4180_field}`), `fallback` (`TableExportOutcome`, `Sqlite3CsvExporter`, `TableDialectBinding`, `FallbackFileRequest`, `TableFallbackResult`, `FallbackFileReport`, `export_table_select_sql`, `export_table_count_sql`, `run_fallback_for_file`), `licence` (re-exports S0 `licence_check`, `notice::notice_leaf`, and `oralic::{ASUPERSYNC_RIDER_SHA256,FVS_2027_1_1_REV_PREFIX,OpenDecisionState,DecisionBlock,ComponentDisposition,SbomComponent,BuildReceiptRow,OpenDefaults,OralicReport,extract_single_toml_block,parse_decision_block,parse_decision_markdown,parse_sbom_toml,parse_builds_toml,check_oralic_bytes,check_oralic,classify_oralic_export}`), `mirror` (`cas::{CasStore,IngestCasStore,PublishFault,PublishHooks}`, `identity::{MirrorContact,decode_mirror_identity_toml,publisher_of,resolve_contact}`, `perturb::{PerturbCase,PerturbResult,RegisteredObject,verify,perturb_check}`, `subexit::{GATE_DATA_02_NOT_RUN,LDAF_SOURCE_KEY,Week1Roster,FirewallBinding,PinnedQueryRef,CapturedSubexitInput,PendingSubexitInput,StagedSnapshotInput,SubexitRequest,RehashCounts,SubexitEntry,PendingRowRecord,InfoSetCoverageRow,MissingStreamSnapshot,SubexitRecord,SubexitOutcome,build_week1_subexit}`, `ManifestRow`, `decode_week1_manifest_toml`, `OraclePin`, `OraclePins`, `verify_tool_pins`, `verify_tool_pins_live`, `TermsCheck`, `CaptureOutcome`, `MirrorWorkspace`, `RateLimiter`, `HttpTransport`, `CurlTransport`, `ArchiveLister`, `BsdtarLister`, `StoredZipLister`, `mirror_role_check`, `redact_argv`, `redirect_allowed`, `capture`, `capture_with`, `admit_week1_with`), `parity` (`FF_ORA_SQLITE3_ID`, `GATE_INT_FSQL_02_ID`, `KILL_SUB_FSQL_ID`, `M0_DEFAULT_SCOPE`, `DEFAULT_WALL_BUDGET_MS`, `DEFAULT_PEAK_RSS_BUDGET_KIB`, `KILL_ASSESSMENT_DOMAIN`, `Sqlite3PinRow`, `Sqlite3Probe`, `SchemaEntry`, `TableMeasurement`, `ReaderMetrics`, `BudgetLimits`, `OracleReadOutcome`, `CandidateReadOutcome`, `FileParityInput`, `TableComparison`, `FileParityOutcome`, `FileParityReport`, `GateParityReport`, `GateParityRequest`, `FixtureManifestEntry`, `RegisterOutcome`, `render_sqlite3_pin_toml`, `parse_sqlite3_pin_row`, `verify_sqlite3_pin`, `read_database_via_sources`, `evaluate_file_parity`, `evaluate_gate_parity`, `build_fixture_manifest_p8`, `verify_fixture_manifest_p8`, `register_fsql02_run_slot`), `quarantine` (`ImportQuarantineRegion`, `QuarantineContext`, `CellOutcome`, `CellReaderFn`, `CellReaderRegistry`, `register_cell_reader`, `plain_cell_reader`, `verify_conservation`, `run`), `revoke` (`PromotedArtifact`, `TombstoneJournal`, `WithdrawCommand`, `WithdrawOutcome`, `WithdrawDriver`, `LocalExchangeDriver`, `RecordingWithdrawDriver`, `RevocationTrigger`, `KillAssessmentArtifact`, `GuardStatus`, `GuardReport`, `compute_reverse_closure`, `compute_reverse_closure_with_seeds`, `read_evidence_sha256`, `is_canonical_terms_record_path`, `build_kd03_assessment`, `evaluate_guard_with`, `check_input_closure_not_revoked`, `open_promoted_checked`, `detect_linkage_join`, `verify_rebuilt_clean`, `verify_restricted_receipts_retained`, `ref275_source_revoked`, `m2_drill::{GuardCompareRequest,M2DrillCase,M2DrillReport,M2DrillRequest,RebuildSpec,RebuiltArtifact,cas_root_of,collect_tree_digests,matches_continuous_guard_terms,replicate_graph_verified,run_m2_revocation_drill,tree_inventory_digest}`), `sources` (`SqlValue`, `TableData`, `TableReader`, `read_table`, `fiadb::{FiadbPin,EvalSelect,FiadbQuery,FiadbRows,VintageRevision,SnapshotDatabase,MirrorIndex,FiadbHandle,EvalidAuditEntry,EvalidAudit,open_pinned,open_pinned_from_admitted,query,query_with_revision,volume_edition_from_dialect,check_same_volume_edition,combine_estimates,check_revision,sql_value_to_cell,format_sqlite_literal,sqlite_literal_cell_reader,check_no_defuzz_join,is_fiadb_source_id,check_manifest_fiadb_pins,audit_evalid}`, `southern_prices::{TTPT_SOURCE_KEY,LDAF_SOURCE_KEY,LDAF_SEVERANCE_SOURCE_KEY,UNIT_USD_PER_TON,UNIT_USD_PER_MBF_DOYLE,UNIT_USD_PER_STD_CORD,SOUTHERN_PRICE_UNITS_TOML,SOUTHERN_PRICE_SOURCES_TOML,HELD_TTPT_CONSUMERS,HELD_LDAF_CONSUMERS,PdfTextExtractor,ConversionDigests,CustodyLocator,IssueTokenProvenance,CapturedPriceIssue,AdmittedPriceIssue,PendingPriceIssue,SouthernAdmissionReport,PriceCell,ParsedPriceRow,PriceParseOptions,canonical_southern_source_rows,extract_pdf_text_pinned,admit_southern_issues,check_no_suppressed_zero_coercion,parse_price_table_in_quarantine}`, `auctions_drivers::{UNIT_USD_PER_MBF,UNIT_CAD_PER_M3,REQUIRED_DECLARED_DRIVERS_42,AUCTION_UNITS_TOML,AUCTION_DRIVER_SOURCES_TOML,PresaleBreakdown,PresaleHeaderKind,PresaleHeaderRow,PresaleHeaderRegistry,OpenFcst3Overrides,PresalePackageInput,StagedPresaleResult,CapturedDriverRelease,AdmittedDriverRelease,PendingDriverRelease,DriverAdmissionReport,AuctionLotRecord,canonical_auction_driver_source_rows,parse_presale_headers_toml,build_presale_manifest,stage_and_classify_presale,check_declared_drivers_42,select_forecast_resolver,url_host,admit_auctions_and_drivers,parse_auction_lots_in_quarantine}`, `week1::{SelectionTier,SelectionLine,StorageZone,StoredObjectRef,PendingAdmission,CapturedRelease,GdalProbe,GdalMaskExtractor,MaskCasArtifact,MaskBuildRequest,is_valid_iso_date,parse_selection_markdown,pending_268,resolve_licence_e1,safe_filename_component,verify_and_store_capture,store_coverage_mask,build_mask_via_pinned_gdal,escape_json_str,write_canonical_file}`, `rasters_soils::{PINNED_TREEMAP_RELEASE,PINNED_LANDFIRE_RELEASE,PINNED_LCMS_RELEASE,PINNED_ECOMAP_RELEASE,KEY_TREEMAP,KEY_LANDFIRE,KEY_LCMS,KEY_SSURGO_PREFIX,KEY_3DEP,KEY_ECOMAP07,KEY_TIGER_ROADS,KEY_EDW_ROADS,HELD_LANDBASE_CONSUMERS,HELD_GPKG_CONSUMERS,RASTERS_SOILS_SOURCES_TOML,CANDIDATE_GPKG_DIALECT_TOML,RasterSoilFamily,AdmittedRasterSoilRelease,GpkgNomination,RasterSoilConfig,RasterSoilAdmissionReport,canonical_rasters_soils_source_rows,classify_raster_soil_key,validate_landfire_products,check_treemap_use,admit_rasters_soils,produce_extent_mask_gdal,store_ssurgo_forprod_mask,read_gpkg_user_table,parse_candidate_gpkg_dialects,cell_is_bytes}`, `federal_at_risk::{MIN_RDA_LOBLOLLY_TRIALS,KEY_GHGRP_AA,KEY_TPO_PREFIX,KEY_IDS_PREFIX,KEY_TREESEARCH,KEY_RDA_PREFIX,HELD_GHGRP_CONSUMERS,HELD_TPO_CONSUMERS,HELD_IDS_CONSUMERS,HELD_TREESEARCH_CONSUMERS,HELD_RDA_CONSUMERS,FEDERAL_AT_RISK_SOURCES_TOML,FederalAtRiskFamily,AdmittedFederalRelease,FederalAtRiskConfig,FederalAdmissionReport,canonical_federal_at_risk_source_rows,classify_federal_key,extract_ids_year,is_fpl_market_review,admit_federal_at_risk,produce_ids_extent_mask_gdal,store_ids_extent_mask,guard_tpo_outputs}`, plus `fsql02::{FORMAT_FSQL02_1,FSQL02_IEEE754_PROBE_SQL,FSQL02_IEEE754_PROBE_EXPECTED,FSQL_SCOPE_MINI_GOLDEN_HEX,FSQL02_EMPTY_GOLDEN_HEX,Fsql02Tag,render_cell,quote_ident,sqlite3_cell_select_expr,frame_cell,frame_sql_value,frame_row,parse_framed_row,table_hash,hash_table_data,is_sqlite_internal_table,is_gpkg_rtree_table,is_in_scope_table,filter_in_scope_tables,fsql_scope_mini_table_t}` and `BD-099` Week-1 re-exports in `fiadb`).

## Invariants and guards

- `INV-DATA-1` / `G-DATA-LIC`: `LicenceSet.sources` (never `tiers`) decides admission and export; T4 is banned in `PublicCore` (`251`) and entitlement-gated in `TenantOverlay` (`274`); T3 blocks raw bytes and verbatim runs above `max_verbatim_bytes` (`264`); obligation conflicts fail closed (`276`).
- `INV-DATA-2` / `G-DATA-CONF`: Prohibits FIA `PLT_CN` / perturbed-coordinate joins to NAIP, 3DEP lidar, parcels, or pixel products (`252`); `PLT_CN`↔TreeMap joins remain strictly internal to `ingest/`; blocks TPO mill-level, redacted-backfill, sub-cell, and differencing inversions (`252`) while permitting non-TPO weighted shares of published cells; strips `pii` columns and scans residual text without leaking dictionary tokens (`265`/`266`); gates OCAP sovereign data on `agreement` + `ReferenceOnly` (`410`).
- `INV-DATA-3` / `FMT-NOTICE-1`: Deterministic LF-only `NOTICE.txt` + P-8 `attribution.json` for T2 sources (`notice_digest` = SHA-256 of P-8 `NoticeBundle` JSON); stale/missing notice or `terms_sha256` refuses `253`.
- `INV-DATA-4` / `G-DATA-ABS`, `G-DATA-OBS`, `G-DATA-SYNTH`: Mandatory `CoverageMask` for IDS/GEDI/SSURGO/NAIP; std-only half-open even-odd WKT ring evaluation (holes by parity, pure `f64`); zero-coercion ban preserving quarantine `Redacted` (`254`); single-pixel `Imputation` refuses `255`; non-measured methods refuse `256`; shared-lineage double counting refuses `273`; `synthetic` or `Transferred` oracle inputs refuse `259`.
- `INV-DATA-5` / `G-DATA-VINT` (`BD-100`, §33.5): `sources::fiadb` requires exactly one explicit `EVALID` matching `POP_EVAL_TYP` (`EXPCURR|EXPGROW|EXPMORT|EXPREMV`, refusing missing/mixed evaluations with `257`), pins `snapshot_sha256` + `modified_date` (from `DataSourceRecord.vintage_tag`) + `volume_edition` (from the FIADB `registries/dialects.toml` `qty` `method`, `B3D-WP-03-87`, refusing incomplete pins or mismatched `MODIFIED_DATE` with `258`), never opens or substitutes a newer mirrored release (`267`, `218` on tampered bytes), logs later revisions separately (`270`) without altering first-release bytes, refuses mixed NSVB/CRM volume editions (`113`), traverses `POP_EVAL -> POP_EVAL_TYP -> POP_ESTN_UNIT -> POP_STRATUM -> POP_PLOT_STRATUM_ASSGN -> PLOT -> COND / TREE` deterministically sorted by `(PLOT.CN, TREE.CN)`, and aligns `SqlValue::RealBits` / `Blob` / `Null` bit-for-bit with `sqlite-literal` quarantine exports (`B3D-WP-03-55`).
- `INV-DATA-6` / `INV-DATA-9` (`BD-098`): `mirror::capture_with` checks kernel effective UID before any I/O (`330`, zero env/flag overrides), returns `Pending` (`268`) with zero requests for missing or unset publisher contacts, verifies FF-ORA `curl`/`bsdtar` SHA-256 + version pins (`526`), enforces aggregate per-publisher rate caps (unset `1/s`, SEC `<= 10/s`) and exact `redirect_hosts` matching (no subdomains), redacts credential-bearing argv elements to `<redacted>`, keeps raw headers, protected/T3 payloads, and changed-terms captures strictly in mode-`0700` `custody/` (terms drift stays `Pending/268`, never fires `KILL-DATA-03`), preserves the first canonical receipt on `Restated` (`270`), never writes a witness or ledger record, and verifies offline via `mirror::perturb::{verify,perturb_check}` (`267` missing, `218` tampered, `268` failed fetch, zero live substitution).
- `INV-DATA-7` / `FMT-CORPUS-1` (`BD-107`, §33.8): emits immutable public-only manifests (zero held-out selection, seed, or key input/output; `corpus_id` is deterministic `<tier>-<YYYY-MM-DD>` of latest source `retrieved.hi`; immutable identity is `FMT-CAS-1` root); enforces `src.mvc_tier <= manifest.tier` (`218` at decode), excludes T4 (`251`) and MVC-0 lidar/CHM/1 m DEM (`218`), verifies `exchange/` promoted roots without decoding `FMT-LB-1` (`267`/`218`), binds `FMT-COVMASK-1` roots (`254`/`267`/`218`) and `NoticeBundle` JSON `SHA-256` (`253`), requires `rows_dropped == 0` (`261`), and absorbs `synthetic` by OR (`259` at real gates).
- `FMT-MILLEVT-1` / `FMT-MILLU-1` (`BD-105`, §33.8): validates event rows with `REF_272` naming 1-based line and key (never `260`), applies `available <= as_of` before `at` (`EC-07`), preserves `receipts != capacity` (`capacity: None` without verified evidence), enforces `<= 0.1%` receipt conservation, CBP count caps, and exact pre-perturbation `retained + fringe + out_of_radius == frame` (`271`, preserving private `MillAudit`), reads only `custody/millkey/<scope_digest>.json` under `fforest-mirror` euid (`330`), perturbs on `[0.85, 0.98] U [1.02, 1.15]` via Philox, and runs `BD-095` dictionary scan (`265`/`266`/uncertain hold) and TPO inversion check (`252`).
- `INV-DATA-8` / `G-DATA-QUAR`: Every inbound file binds a reviewed `FMT-DIALECT-1` row before parsing (`260`); enforces dialect byte/row caps (`261`); classifies each record once (`Redacted > NotObservable > Emitted`); wraps free text in `Untrusted<String>` (`INV-AUTH-8`); keeps external `Sha256` strictly separate from internal `Digest32`; preserves `rows_dropped == 0` and exact row conservation (`261`).
- `FMT-FSQL02-1` / `GATE-INT-FSQL-02` (`BD-113`, §30.11): `sources::fsql02` encodes every declared in-scope cell with disjoint `Fsql02Tag` (`1..=5`) + `u64le` length + §30.11 bytes (REAL as exact `'F' || uppercase 16-hex` IEEE-754 bits, never decimal `quote()`), excludes `sqlite_*` and GPKG `rtree_<t>_<c>{,_node,_parent,_rowid}` while keeping `gpkg_*` metadata in scope, and hashes bytewise-sorted rows (keeping duplicates) under `derive_key("FMT-FSQL02-1")`. `parity` reads candidate tables strictly via `sources::read_table`, verifies `FF-ORA-SQLITE3` SHA-256 + version + `ieee754_to_blob(0.1) == 3FB999999999999A` (`526/6` → `Pending`), classifies oracle non-zero/timeout/truncation/`>2x` as `553/5` `Indeterminate` (never firing `KILL-SUB-FSQL`), `1x..=2x` as `Fail` without kill, and candidate mismatch/truncation/`>2x` as `Fail` arming `KILL-SUB-FSQL` (closed only once `BD-905` pass is bound).
- Week-1 mirror sub-exit (`BD-114`, §33.8): `mirror::subexit` binds `m0_week1_mirror.toml` SHA-256 (`captured + pending == manifest_len > 0`), requires a passing `GATE-DATA-01` `GateRecordId` (`240`), rehashes T1/T2 in `mirror/` CAS and protected objects in `custody/` strictly under `fforest-mirror` effective UID (`330` pre-I/O) with zero network fetches, refuses release/URL/synthetic (`259`) stand-ins, requires exactly one staged `FMT-SNAP-1` per captured stream release and none for other rows (null witness, matching content, terms and vintage, nonempty for `ldaf.quarterly`), preserves the last record on refusal (`218` empty manifest, surplus or conflicting snapshot, `267` missing snapshot), and keeps `pinned_queries` separate and `gate_data_02 = "not_run_here"`.
- `KILL-SUB-FSQL` fallback (`BD-905`, §30.11): `dialects::sqlite_literal` registers the strict `cells = "sqlite-literal"` reader in `CellReaderRegistry::default()` (`transferred = true`, keeping `DataSourceRecord.licence` at T1), rejects REAL outside `qty` and BLOB outside `bytes` with `261` (`B3D-WP-03F-13`), enforces strict RFC 4180 CRLF quoting, and `fallback::run_fallback_for_file` verifies `FF-ORA-SQLITE3` pin (`526/6`), classifies non-zero/timeout/truncation/`>2x` RSS as `553/5` `Indeterminate`, and re-frames parsed literals through `sources::fsql02::{frame_cell,table_hash}` for exact parity with the gate record.
- `KILL-DATA-03` / `FMT-DATATOMB-1` (`BD-112`, `BD-118`, §33.10): `revoke` computes transitive reverse closure (`CAS lineage ∪ LicenceSet.sources`) in `(format_id, digest)` order, checks `fforest-mirror` effective UID pre-I/O (`330`), appends chain-linked P-8 NDJSON tombstones idempotently to `mirror/tombstones.ndjson` (source form for `ExcludedTerms` with owner/counsel record `evidence_sha256`; entry form without `Source` line for `ProtectedLinkage`; terms drift without a record stays `Pending/268`), moves withdrawn entries from `exchange/` to `withdrawn/` keeping receipts and `mirror/receipts/` + `custody/` untouched, refuses subsequent reads of revoked sources/digests with `275` (`SourceRevoked`, exit 7), verifies rebuilt outputs have zero `BD-095` scan hits, and emits `ConfirmedHarmful` `KillAssessment` bytes hashed under `FMT-GATEREC-1/kill-assessment` without spawning OS subprocesses; `revoke::m2_drill` executes the structured M2 revocation drill strictly on a digest-verified replica (`drill/kd03-m2/<replica_digest>/`) reusing `BD-112`'s exact path so live state stays untouched.
- Oracle-lane Landbase producer (`BD-130`, `ADR-LB-03`, `INV-LB-8`): `compile::lbsrc` parses and formats `FMT-LBSRC-1` under the §30.6 TOML subset (`527` outside subset, `157` DEM vertical-ref mismatch, `258` corpus/sha256/tier/vintage mismatch, `218` other semantic violations and MVC-0 lidar/CHM/1 m DEM ban); `compile::oracle` checks `FF-ORA-GDAL`/`FF-ORA-PROJ` pins pre-subprocess (`526/6`), maps typed `refusal.json` (`131`/`132`/`157`, exit `3`) and exit/timeout/truncation failures (`553/5` with stderr SHA-256), enforces exact integer µm² cell conservation via floor + largest-remainder (`130/8`, ties by canonical `idx`, zero float area reads, disjoint same-tuple faces preserved), invokes shared K0 `fforest-landbase` derivations (`stand_site`, `unit_terrain`, `default_units`, `validate_units`, `is_fragmented`, `adjacent_under`, `true_bearing_ddeg`, `stand_footprints`, `try_opened_at_from`, `compile_routes` with `oracle_lane = true`), tags `Producer::ExternalOracle` and `Transferred` (tag `1`), encodes and self-verifies via `load`, emits an `FMT-ORACLE-1` `OracleCaptureRecord`, stages atomically under `staging/FMT-LB-1/<root>/`, and enforces `110` (exit `2`) before I/O when mixing producers over a `--base` Landbase.

Staging verifies the complete five-file set before reuse. The original capture keeps its
run-specific metadata. Its input, output, licence, oracle, version, tool digest and bead must
match the new conversion. A conflict refuses with 218. An unreadable component refuses with 553.

CSV replay excludes recipe controls, terrain requests and amendment flags. The live recipe
checks the base artifact against its requested ID and producer before reading the sources.
An existing exchange directory takes precedence over staging. The operation file must name the
requested base (135) and include an operation for which `AmendOp::needs_recompiled_tiles`
holds (110). A different producer version refuses with 119. The recipe reads the validated
bytes from a per-run copy. For recompiles the stage 2 capture input is the domain-separated
`FMT-ORACLE-1/recompile-input` digest of the ordinary 32-byte source capture digest followed
by the 32-byte `AmendmentBody::ops_digest()`. The latter includes the base ID.

### PDF layout conversion

On Unix, `mirror::pdf::PinnedPdfText::new(mirror_uid, &pin, limits)` checks the
effective UID, binary SHA-256 and exact version reported by `pdftotext -v`.
The pin names `pdftotext` with an absolute path and a bare version number.
`PdfLimits` supplies `max_pdf_bytes`, `max_layout_bytes` and a per-process
`timeout`. All three must be positive. Each conversion checks the UID again,
checks the executable before and after use and invokes `-layout - -`. Linux
uses the checked file descriptor through procfs. Other Unix systems use the
pinned path, which must remain under the operator's control.

The mirror transmits document and layout bytes over an anonymous local socket.
It discards document diagnostics and rejects partial output on a nonzero exit,
timeout or size violation (553). Role and tool failures (330 and 526) stop both
admission and presale staging. An ordinary conversion failure leaves a presale
manifest nonqualifying with a reason and no text digest.

For the three opt-in tests, supply the fixture host's absolute path, bare
version and lowercase digest as `pdf_tool`, `pdf_version` and `pdf_sha` in the
invoking shell. Select a worker with that exact installation. From the repo root run

```bash
rch exec --require-remote --worker "$worker" -- cargo test -j 2 --locked \
  --manifest-path ingest/Cargo.toml -p fforest-ingest --lib \
  --config "env.FFOREST_TEST_PDFTOTEXT=\"$pdf_tool\"" \
  --config "env.FFOREST_TEST_PDFTOTEXT_VERSION=\"$pdf_version\"" \
  --config "env.FFOREST_TEST_PDFTOTEXT_SHA256=\"$pdf_sha\"" \
  -- installed_converter --ignored --nocapture
```

The fixture variables apply only to tests. They cannot activate a publisher
dialect or approve an FF-ORA tool.

### Southern stumpage prices

`southern_prices::admit_southern_issues` selects protected TTPT and LDAF issues by
manifest source, release and URL. Identical retries count once. Conflicting publications
refuse 270 and a terms change holds the issue (268) before conversion. Both quarterly
and annual Louisiana records are validation-only.

For a reviewed pipe-delimited layout, call `SouthernAdmissionReport::ttpt_stumpage_counts`
with the configured mirror UID, dialect registry, issue options, independently pinned
text digest and complete expected row keys. Supply each product and region identifier
in the dialect's ID-column order. The reader binds the original PDF, conversion, issue
method, tokens, headers and units before counting. Repeated or missing rows refuse 261.
`TtptStumpageCounts` contains the release, digests and three quantity counts. Exactly
half redacted is within the price limit. Delivered columns are excluded and absent
prices remain in the denominator. Row-level precedence in the quarantine report is
unchanged. This calculation does not select the two issues or issue a gate verdict.

### Provisional FIADB support

`sources::fiadb::run_and_log_open_data_1_query` and
[`fiadb_counts.sql`](src/sources/fiadb_counts.sql) use the BD-099 predicate. Give a single
positive EVALID per state with exactly one matching `POP_EVAL` row for that state and at least
one assignment. Missing or mixed selections refuse 257. Count assigned plots with a planted
loblolly condition, a previous key and a measurement year from 2015 through 2025 inclusive.
A current plot contributes once. Repeated eligible rows must agree on the previous key,
measurement year and county. Each county must be an integer from 1 through 999. Conflicting
visits, self-links, missing counties and wrong-state visits refuse 218 before log creation.

The SQL takes `:state_fips` and `:pinned_evalid`. A refusal returns no usable counts.
Only aggregates leave the visit calculation. These provisional totals do not establish county
roster membership, a valid §14 growth pair, population edition or a GATE-WEDGE-01 verdict.

The separate [SQLite command](../../fiadb_counts.py) can extend the shared query at
its two SQL comments for a pinned TX or LA growth selection. It checks `POP_EVAL_TYP`
for EXPGROW, requires a reviewed classification for every provisional county and
counts a visit toward growth only with a positive numeric `PLOT.REMPER`. It refuses
inconsistent periods or ambiguous evaluation keys. The release date, NSVB edition
and county roster are supplied by the selection. The default output contains
totals, shortfalls and provenance. The Rust Week-1 log remains provisional.

With a growth selection, `--county-support` adds sorted, unique five-digit
FIPS for counties with a positive interval after visit deduplication. It
uses the same eligible visits as the totals. The statewide list and its
regional subset must reconcile with their respective counts. No visit key,
coordinate or county-level pair count is exported. The option also works on
the captured ZIP path. It changes the SQL digest only when requested.

### County weather for remeasurement pairs

`compile::daymet::CountyWeather` accepts a fixed roster of Daymet cells
and the fraction of each 1 km cell inside one county. Use cell-centre
latitude and supply the county intersection independently of any FIA plot.
The reducer sums daily precipitation minus Hargreaves PET on Gregorian
days 1 through 365, including February 29 and omitting December 31 in a
leap year. Cell totals are weighted in cell ID order. Missing days or
cells invalidate the county-year. Invalid readings, conflicting dates and
duplicate keys refuse 218 before installation.

`DaymetCountyTable::water_mm_y` averages county totals from the year after
the previous measurement through the current measurement, inclusive. It
returns mm/year, `OutsideMirror` for intervals outside 1980–2024,
`NoEvidence` for an absent county or `Unrecorded` for incomplete years.
The lookup has no plot identifier or coordinate argument. The reducer does
not retrieve Daymet or certify the supplied boundary intersection.

### FIA remeasurement pairs

`compile::fiapair::compile` takes reviewed, typed state panels, a county
weather table, the two publication cuts and the ingest secret. Each state
in the requested subset of AL, LA, MS and TX needs a pinned release, a
snapshot SHA-256, the expected volume edition (258) and the
`FiaTpoProtected` marker. Retain the joined label with all three outputs.
For each state and evaluation type select the last publication through the
training cut and the last subsequent publication through the holdout cut.
Break ties by the larger evaluation ID. Missing or conflicting evaluations
refuse 257. The first observed release takes precedence over the fallback
of 14.4 mean months from inventory year-end.

Follow plot predecessors through unselected visits. Collapse identical
visits and refuse conflicts or broken chains. Both cohorts require a planted
loblolly condition at the previous visit (STDORGCD 1 and FORTYPCD 161 on
the same condition), growth or mortality membership and positive REMPER.
Keep the current condition ID, forest type, origin and treatment history in
the pair. Changing forest type after harvest cannot release a held lineage.
Pair eligibility alone does not select individual conditions for fitting.
Freeze the held epochs before linking outcomes and exclude *every* earlier
pair in a held lineage. Report out-of-range holdout years separately. Never
replace an absent county balance with zero.

The two `FiaPairCorpus` files and the pre-outcome `FiaHoldoutManifest` use
S0 `FMT-FIAPAIR-1`. The manifest binds both files. Pair and lineage IDs
use different key domains. The compiler rejects plot and tree control
numbers copied into outgoing text, including custom quantity bases (218).
For initial stems use previous density, diameter and sampled shares by
plot basis to calculate condition basal area. Keep negative and zero
diameter changes. Preserve the observed measurement protocol. A missing
status is counted separately from mortality, removal and ingrowth.

`compile::fiapair::prepare_mfia` binds previous conditions and sampled
bases to training rows in memory. Keep those inputs in quarantine with
the protected panel. Only S0 data types are shared with the growth crate.
The three original files keep their meaning. A live fitting workflow still
needs an approved way to supply the missing previous conditions.

The synthetic replay exercises this interface. The source reader still
has to supply reviewed evaluation membership, status and protocol mappings,
condition links and sampled shares. This compiler makes no live custody,
fact-receipt, exchange or validation decision.

### Hazard source intake (`ff-wp-11-a07.4`, `ff-wp-11-a07.5`)

`sources::hazard` implements pinned quarantine intake over HURDAT2 tracks, NOAA Storm
Events county reports, and a strictly separated optional MVC-1 USDM weekly D0–D4 drought
covariate (`HazardSourcePin`, `Hurdat2TrackRow`, `StormEventReportRow`, `UsdmWeeklyRow`,
`HoldoutManifest`, `HazardIntakeBundle`, `run_hazard_intake`). It preserves many-to-many
track↔report links, isolates pre-1984 tracks into `hurricane_marginal_prior` separate
from contiguous 2- or 3-year `1984..=2025` joint blocks, keeps derived wind swaths
explicitly flagged, deduplicates byte-identical alias retransmissions, retains withdrawn
corrections in `withdrawn_provenance` across `as_of` cuts, refuses re-encoded held-out
storms (`218`), USDM-as-hurricane cross-consumption (`256`), pre-2000 USDM backcasts
(`258`), future releases (`258`), changed terms with identical bytes (`268`), and
synthetic promotion to real event sets (`259`), while holding unapproved T3 USDM
cleanly so storm-only runs proceed without restricted payload leakage (`264`).

### Owned `Producer::FforestGeo` stages 1–10 and disk loader (`BD-137`, `BD-138`)

`compile::geo` runs stages 1 (`admit`), 2 (`parse`), 3 (`validate`), 4 (`project`), 5 (`overlay`),
6 (`terrain`), 7 (`topology`), 8 (`openings`), 9 (`routes`), and 10 (`seal`) strictly in-process
via `fforest-geo` (`V -> V` DAG edge in `registries/layers.toml`), emitting sealed `FMT-LB-1`
artifacts tagged `Producer::FforestGeo { version }` with `EvidenceClass::Derived` (tag `0`),
exact per-Stand `ExactFaces` `footprints`, sorted stage receipts (`1..=5, 10` for coverage-only
seals; `1..=10` when stage 6–9 inputs/flags are present), per-tile `--base/--ops` recompile
support (refusing `110`/exit 2 pre-I/O when mixing with an `ExternalOracle` base), and atomic
staging under `staging/FMT-LB-1/<root>/`. `compile::geo::disk_load` decodes on-disk GeoTIFF/COG
DEMs (validating horizontal CRS `132` and vertical reference `157`, zero pre-resampling), sparse
10 m tiles, FBFM40 fuel rasters, road & hydro polylines (projected via `fforest_geo::crs::project_layer`),
openings CSVs, eco-subsections, and unit landings from `--source-dir` into `compile_geo_full`
when invoked via `fforest-ingest landbase compile --producer fforest-geo [--terrain-subgrid smz,cable]`.

### Public US government biophysical survey compilers (`compile::biophysical`)

`compile::biophysical` (Layer V, std-only, `#![forbid(unsafe_code)]`, `BitwisePortable` via
`fforest_core::lift::det`) compiles public-domain US government timberland surveys across nine
major US regions: USGS 3DEP DEM patches (`compile_3dep_dem_patch`: Horn 3×3 slope/aspect, 8-sector
ray-marched horizon elevation angles, TPI, D8 TWI, TOPEX), USDA NRCS SSURGO/gNATSGO soil map units
(`compile_ssurgo_mapunit`, enforcing mandatory `CoverageMask` / `G-DATA-ABS` `254` and preserving
absent fields as `Known::Unknown`), ORNL Daymet V4 R1 daily weather extremes and FAO-56 VPD
(`compile_daymet_biophysical_year`), PRISM 800 m 30-year monthly climate normals
(`parse_prism_monthly_normals_csv`), USGS NWIS daily streamflow gauge flood inundation
(`compile_usgs_nwis_flood_year`), USGS/USFS MTBS dNBR wildfire severity & Byram fireline intensity
(`compile_mtbs_fire_forcing`, gated by mandatory `CoverageMask` `254`), NOAA NCEI Storm Events wind
and freezing-rain ice glaze (`parse_ncei_storm_events_csv`), NOAA HURDAT2 tropical cyclone tracks
and Holland radial wind swaths (`parse_hurdat2_csv`, `compile_hurdat2_wind_exposure`), NOAA
CPC/PSL Gulf Stream / AMO / ENSO / NAO / PDO teleconnection tables (`parse_noaa_ocean_indices`),
and USFS FHP/IDS pest aerial surveys (`compile_ids_pest_pressure`, strictly gated by `CoverageMask`
`254` so unflown stands stay `Unknown`). Exercised via `fforest-ingest --lib compile::biophysical::tests`.

## Refusals

Emits catalogue-backed refusals from `registries/refusals.toml`: `105` (`BasisMismatch`), `106` (`LogRuleMix`), `110` (invalid dispatch argv or producer-base mix), `113` (`MeasurandFamilyMix`: mixed NSVB/CRM FIADB volume editions), `130` (`LandbaseNotConserved`), `131` (`InvalidGeometry`), `132` (`UnregisteredCrs`), `157` (`VerticalReferenceMismatch`), `218` (schema/integrity violations), `240` (gate definition/registration or missing passing gate record), `251` (T4 banned in `PublicCore`), `252` (FIA de-fuzz / TPO inversion / NWOS microdata), `253` (missing/stale T2 notice or `terms_sha256`), `254` (coverage-mask violation / absence coerced to zero), `255` (single-pixel imputation as stand truth), `256` (model/imputation/simulation offered as `Measured`), `257` (`FiaEvalidAggregationError`: missing or mixed `EVALID` in FIADB query), `258` (vintage/release mismatch or unpinned FIADB snapshot), `259` (synthetic/transferred input at real gate), `260` (unregistered dialect / shared token / unregistered cell reader), `261` (over-cap, malformed row, or row-conservation loss), `264` (T3 raw or verbatim export), `265` (parcel PII / sensitive field residue), `266` (real-entity name in synthetic world), `267` (missing registered mirror/CAS artifact), `268` (pending/unavailable fetch, unset contact, unlisted redirect, or terms change), `270` (vintage restatement preserving first canonical receipt), `271` (mill universe conservation or CBP count cap failure), `272` (`FMT-MILLEVT-1` malformed row naming line and key), `273` (shared-lineage confirmation overcount), `274` (missing/expired/out-of-scope tenant entitlement), `275` (`SourceRevoked`: tombstoned source or digest under `KILL-DATA-03`, exit 7), `276` (conflicting source obligation join), `330` (mirror-only leaves restricted to `fforest-mirror`), `410` (untokened/custodial OCAP dataset), `526` (unpinned FF-ORA oracle tool), `527` (TOML outside §30.6 subset), and `553` (I/O or converter failure).

## No claims

- Makes no legal determination; `LicenceTier`, `ProductPolicy`, and `Entitlement` implement project engineering policy (§33.4).
- Does not ship or read production `custody/dictionary.toml` (owner-managed under `fforest-mirror`).
- Does not claim `fsqlite = "=0.5.1"` lock admission (`BD-091`), live `FF-ORA-SQLITE3` fixture execution (`BD-113`/`BD-905`), lab-runner `FF-ORA-GDAL`/`FF-ORA-PROJ` binary SHA-256 pins or `oracle_kat_basket.lb1` (`BD-130`, blocked on pinned GDAL/PROJ outside this host), or owner-supplied `FMT-MIRROR-ID-1` publisher `user_agent`/`redirect_hosts` rows (`BD-098`) in this slice.

## Stack, lifts and analogues

- Depends solely on `fforest-core` (S0, std-only, `#![forbid(unsafe_code)]`), `fforest-geo` (V, std-only, same-layer DAG edge `fforest-ingest -> fforest-geo` in `registries/layers.toml`, `#![forbid(unsafe_code)]`), and `fforest-landbase` (K0, std-only, transitive `fforest-claim`, `#![forbid(unsafe_code)]`) for canonical P-8 JSON, `Sha256`, `Digest32`, `cas::Builder`, `registry` (§30.6 TOML subset), `refusal`, `time`, `authz`, `units`, `data_contract`, pure-Rust raster/vector/CRS/exact-overlay kernels, `FMT-LB-1` codec, and shared Landbase derivations. No GDAL/PROJ crate or binary is linked.
- External crate `fsqlite = "=0.5.1"` (confined to `sources`) remains pending lock admission in `BD-091`.

## Verbs and gates

- Binary `fforest-ingest` provides the single-leaf dispatcher registering all 10 leaves (`corpus-audit`, `corpus-build`, `landbase compile`, `license-check`, `mirror`, `notice`, `quarantine`, `resolver-snapshot`, `scan`, `verify`; `BD-108`, `BD-130`, B3D-WP-03-83, -85, B3D-WP-04-07).
- Enforces controls tested by `GATE-DATA-01` (`BD-109`), `check-allowlist`, `check-caps`, `check-contracts`, `check-crossings`, `check-features`, `check-layers`, `check-names`, and `check-refusals`.

## Split or retirement

No split planned through M4 (§31.4).
