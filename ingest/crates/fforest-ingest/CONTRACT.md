# fforest-ingest contract

Status: active M0 firewall core and mirror engine (`BD-093`, `BD-094`, `BD-095`, `BD-096`, `BD-097`, `BD-098` library engine, plus `BD-091` single-leaf binary dispatcher; `fsqlite = "=0.5.1"` lock admission remains open on `BD-091`, owner publisher contact rows remain unset in `FMT-MIRROR-ID-1` on `BD-098`). Version: 0.0.0. Determinism: pure P-8 canonical JSON output and deterministic BLAKE3/SHA-256 digests; wall-clock and monotonic reads confined strictly to `fforest-ingest::clock`.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): mirrors, licence tiers, FMT-NOTICE-1 attribution generation, confidentiality/PII/OCAP guards, coverage-mask evaluation, FMT-DIALECT-1 quarantine (`ImportQuarantineRegion`) → Landbase/corpora; bin `fforest-ingest` runs one data leaf per call and emits one P-8 `IngestLeafResult` line. Layer: V ingest (asupersync-free) (§31.5). Closure: ingest. Unlocked at M0.

## Ownership and exclusions

- Owns `ImportQuarantineRegion` (`fforest-ingest::quarantine`), which is never defined or re-exported in any `main`-workspace crate.
- Owns ingest-side FMT-DIALECT-1 reader (`fforest-ingest::dialects`), `BD-098` mirror capture engine, Week-1 admission, `FMT-MIRROR-ID-1` contact decoder, offline perturbation verifier, and `FMT-CAS-1` file store (`fforest-ingest::mirror::{cas,identity,perturb}`, framed strictly through S0 `fforest-core::cas`), confidentiality/de-fuzz/TPO-inversion/residual-scan/OCAP guards (`fforest-ingest::confidentiality`), WKT even-odd coverage-mask evaluator (`fforest-ingest::compile::mask`), and FMT-NOTICE-1 writer (`fforest-ingest::licence::notice::notice_leaf`).
- Confines wall-clock and monotonic clock reads (`std::time::{SystemTime,Instant}::now`) strictly to `fforest-ingest::clock` (INV-CX-1).
- Confines mirror subprocess spawning (`curl`, `bsdtar`) strictly to `fforest-ingest::mirror` (INV-CX-1).
- Confines future `fsqlite` reads strictly to `fforest-ingest::sources` (no `fsqlite` types leak into sibling modules or `main`).
- Excludes `asupersync`, `fforest-ledger`, `fforest-runtime`, and all `main` crates except S0 (`fforest-core`). Never selects held-out draws (INV-DATA-7).

## Public types and formats

- Exchanges frozen S0 formats (`INV-SUB-1`): `FMT-DATASRC-1` (`DataSourceRecord`, `SourceRow`, `MirrorReceipt`, `QuarantineReport`, `EmittedRow`, `EmittedCell`, `RowState`, `IngestLeafResult`), `FMT-CORPUS-1` (`ValidationCorpusManifest`), `FMT-COVMASK-1` (`CoverageMask`), `FMT-NOTICE-1` (`NoticeBundle`, `NoticeLine`), `FMT-DIALECT-1` (`registries/dialects.toml`), and `FMT-CAS-1` (4 MiB raw leaves, fanout-16 BLAKE3 nodes).
- Public modules: `bin_dispatch` (`LeafFn`, `main_with`, `staging_dir`), `clock` (`host_micros`, `host_now`, `mirror_bounds`, `MonotonicTick`), `compile` (`mask::inside`, `apply_mask`, `check_absence`, `verify_mask_binding`, plus S0 `obs_guard` re-exports), `confidentiality` (`JoinSpec`, `JoinKeyKind`, `check_join`, `TpoKeyedOutput`, `TpoValueOrigin`, `PublishedTpoCells`, `check_tpo_inversion`, `Dictionary`, `DictClass`, `ScanResult`, `load_dictionary`, `parse_dictionary`, `normalize_tokens`, `scan`, `check_undeclared_fields`, `scan_emitted_parcel_residue`, `check_synthetic_names`, `SovereignReceipt`, `check_sovereign`, `check_markers`, `scan_leaf`, `scan_leaf_with`), `dialects` (`DialectRegistry`, `DialectRow`, `DialectColumn`, `ColumnRole`, `QtyColumnSpec`, `ContainerKind`, `CellEncoding`, `SupportTag`, `load`, `load_with_units`, `parse_bytes`, `bind`, `check_qty_pool_compatibility`), `licence` (re-exports S0 `licence_check` and `notice::notice_leaf`), `mirror` (`cas::{CasStore,IngestCasStore,PublishFault,PublishHooks}`, `identity::{MirrorContact,decode_mirror_identity_toml,publisher_of,resolve_contact}`, `perturb::{PerturbCase,PerturbResult,RegisteredObject,verify,perturb_check}`, `ManifestRow`, `decode_week1_manifest_toml`, `OraclePin`, `OraclePins`, `verify_tool_pins`, `verify_tool_pins_live`, `TermsCheck`, `CaptureOutcome`, `MirrorWorkspace`, `RateLimiter`, `HttpTransport`, `CurlTransport`, `ArchiveLister`, `BsdtarLister`, `StoredZipLister`, `mirror_role_check`, `redact_argv`, `redirect_allowed`, `capture`, `capture_with`, `admit_week1_with`), `quarantine` (`ImportQuarantineRegion`, `QuarantineContext`, `CellOutcome`, `CellReaderFn`, `CellReaderRegistry`, `register_cell_reader`, `plain_cell_reader`, `verify_conservation`, `run`), `sources` (`SqlValue`).

## Invariants and guards

- `INV-DATA-1` / `G-DATA-LIC`: `LicenceSet.sources` (never `tiers`) decides admission and export; T4 is banned in `PublicCore` (`251`) and entitlement-gated in `TenantOverlay` (`274`); T3 blocks raw bytes and verbatim runs above `max_verbatim_bytes` (`264`); obligation conflicts fail closed (`276`).
- `INV-DATA-2` / `G-DATA-CONF`: Prohibits FIA `PLT_CN` / perturbed-coordinate joins to NAIP, 3DEP lidar, parcels, or pixel products (`252`); `PLT_CN`↔TreeMap joins remain strictly internal to `ingest/`; blocks TPO mill-level, redacted-backfill, sub-cell, and differencing inversions (`252`) while permitting non-TPO weighted shares of published cells; strips `pii` columns and scans residual text without leaking dictionary tokens (`265`/`266`); gates OCAP sovereign data on `agreement` + `ReferenceOnly` (`410`).
- `INV-DATA-3` / `FMT-NOTICE-1`: Deterministic LF-only `NOTICE.txt` + P-8 `attribution.json` for T2 sources (`notice_digest` = SHA-256 of P-8 `NoticeBundle` JSON); stale/missing notice or `terms_sha256` refuses `253`.
- `INV-DATA-4` / `G-DATA-ABS`, `G-DATA-OBS`, `G-DATA-SYNTH`: Mandatory `CoverageMask` for IDS/GEDI/SSURGO/NAIP; std-only half-open even-odd WKT ring evaluation (holes by parity, pure `f64`); zero-coercion ban preserving quarantine `Redacted` (`254`); single-pixel `Imputation` refuses `255`; non-measured methods refuse `256`; shared-lineage double counting refuses `273`; `synthetic` or `Transferred` oracle inputs refuse `259`.
- `INV-DATA-6` / `INV-DATA-9` (`BD-098`): `mirror::capture_with` checks kernel effective UID before any I/O (`330`, zero env/flag overrides), returns `Pending` (`268`) with zero requests for missing or unset publisher contacts, verifies FF-ORA `curl`/`bsdtar` SHA-256 + version pins (`526`), enforces aggregate per-publisher rate caps (unset `1/s`, SEC `<= 10/s`) and exact `redirect_hosts` matching (no subdomains), redacts credential-bearing argv elements to `<redacted>`, keeps raw headers, protected/T3 payloads, and changed-terms captures strictly in mode-`0700` `custody/` (terms drift stays `Pending/268`, never fires `KILL-DATA-03`), preserves the first canonical receipt on `Restated` (`270`), never writes a witness or ledger record, and verifies offline via `mirror::perturb::{verify,perturb_check}` (`267` missing, `218` tampered, `268` failed fetch, zero live substitution).
- `INV-DATA-8` / `G-DATA-QUAR`: Every inbound file binds a reviewed `FMT-DIALECT-1` row before parsing (`260`); enforces dialect byte/row caps (`261`); classifies each record once (`Redacted > NotObservable > Emitted`); wraps free text in `Untrusted<String>` (`INV-AUTH-8`); keeps external `Sha256` strictly separate from internal `Digest32`; preserves `rows_dropped == 0` and exact row conservation (`261`).

## Refusals

Emits catalogue-backed refusals from `registries/refusals.toml`: `105` (`BasisMismatch`), `106` (`LogRuleMix`), `110` (invalid dispatch argv), `218` (schema/integrity violations), `251` (T4 banned in `PublicCore`), `252` (FIA de-fuzz / TPO inversion / NWOS microdata), `253` (missing/stale T2 notice or `terms_sha256`), `254` (coverage-mask violation / absence coerced to zero), `255` (single-pixel imputation as stand truth), `256` (model/imputation/simulation offered as `Measured`), `258` (vintage/release mismatch), `259` (synthetic/transferred input at real gate), `260` (unregistered dialect / shared token / unregistered cell reader), `261` (over-cap, malformed row, or row-conservation loss), `264` (T3 raw or verbatim export), `265` (parcel PII / sensitive field residue), `266` (real-entity name in synthetic world), `267` (missing registered mirror/CAS artifact), `268` (pending/unavailable fetch, unset contact, unlisted redirect, or terms change), `270` (vintage restatement preserving first canonical receipt), `273` (shared-lineage confirmation overcount), `274` (missing/expired/out-of-scope tenant entitlement), `276` (conflicting source obligation join), `330` (mirror-only leaves restricted to `fforest-mirror`), `410` (untokened/custodial OCAP dataset), `526` (unpinned FF-ORA oracle tool), `527` (TOML outside §30.6 subset), and `553` (I/O or converter failure).

## No claims

- Makes no legal determination; `LicenceTier`, `ProductPolicy`, and `Entitlement` implement project engineering policy (§33.4).
- Does not ship or read production `custody/dictionary.toml` (owner-managed under `fforest-mirror`).
- Does not claim `fsqlite = "=0.5.1"` lock admission (`BD-091`), `sqlite-literal` decoding (`BD-905`), or owner-supplied `FMT-MIRROR-ID-1` publisher `user_agent`/`redirect_hosts` rows (`BD-098`) in this slice.

## Stack, lifts and analogues

- Depends solely on `fforest-core` (S0, std-only, `#![forbid(unsafe_code)]`) for canonical P-8 JSON, `Sha256`, `Digest32`, `cas::Builder`, `registry` (§30.6 TOML subset), `refusal`, `time`, `authz`, `units`, and `data_contract`.
- External crate `fsqlite = "=0.5.1"` (confined to `sources`) remains pending lock admission in `BD-091`.

## Verbs and gates

- Binary `fforest-ingest` provides the single-leaf dispatcher registering all 9 leaves (`corpus-audit`, `corpus-build`, `license-check`, `mirror`, `notice`, `quarantine`, `resolver-snapshot`, `scan`, `verify`; `BD-108`, B3D-WP-03-83, -85).
- Enforces controls tested by `GATE-DATA-01` (`BD-109`), `check-allowlist`, `check-caps`, `check-contracts`, `check-crossings`, `check-features`, `check-layers`, `check-names`, and `check-refusals`.

## Split or retirement

No split planned through M4 (§31.4).
