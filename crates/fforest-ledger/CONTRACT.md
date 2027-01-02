# fforest-ledger contract

Status: implemented foundations with formal §0.4 acceptance pending. Version: FMT-CAS-1,
FMT-LEDGER-1, read-only integrity inspection and projection export v1. Determinism: exact integer, hash and canonical-byte operations.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): ledger, CAS, segmentation, forecast registry. Layer: S1 state/runtime (§31.5). Closure: main. Unlocked at M0.

## Ownership and exclusions

`cas` owns local content-addressed storage. `ledger` owns versioned records, frames, committed heads,
single-cell journals, expected-head fencing, retained-anchor validation, orphan recovery, and
G-LEDGER's `FFOREST-REF-235` author-principal guard (BD-065).
`projection` owns disposable views built from the retained journal and verified CAS bodies.
`principal` owns the `ExecutionPrincipalIndex` projection (BD-065, ADR-LEDGER-05) over `LedgerRecord.author`
and v2 `fforest_verify::forecast::SegmentKey`.
`replay` owns `FMT-CERT-1` compute certificates, determinism-class lattice checks (G-DET,
`FFOREST-REF-220`), CAS trace root framing, stored-output digest verification,
`registries/kernels.toml` parsing (BD-066, ADR-DET-01, INV-DET-1, INV-DET-2), and the §12.6
`fforest ledger replay` execution engine (`replay`, `replay_with_env`, `replay_in_store`,
`Availability`, `RetentionIndex`, `ReaderIndex`, `SealedStatus`, `ReplaySpec`, `ReplayReport`,
`KernelCatalog`; BD-067).
`witness` owns `FMT-WITNESS-1` witness receipts, `GitReceive` Ed25519 token verification,
`WitnessKeys` loading, offline verification (`verify_offline`), and `gate_eligible` (`FFOREST-REF-225`)
(BD-068, OPEN-AUTH-10).
`humanact` owns `fforest_ledger::humanact::verify`, the sole capability-gated mint of `VerifiedHumanAct`,
checking `registries/human_keys.toml` (`FFOREST-REF-247` / `325`) (BD-063, B3D-WP-02b-26).
`intake` owns §36.1 verified gate export and addendum intake (`FMT-GATEREC-1`, `FMT-GATE-1`,
`FMT-GATEADD-1`, `FMT-LAYERGRAPH-1`) into `CELL-EVID` (`FFOREST-REF-240`) (BD-540).
`verbs` owns the BD-070 P-8 JSON backing functions for the M0 `ledger` CLI cluster (`head`,
`verify`, `anchor`, `cas get`, `cas verify`, `cert show`, `act digest`, `act commit`) and the
M0 `ledger:operator` OS-group check (`fforest-ledger-operator`, `FFOREST-REF-330`).
`bundle` owns `FMT-BUNDLE-1` offline, read-only ledger bundle verification (`BundleManifest`,
`BundleRegistration`, `BundleReport`, `verify_bundle`, `verify_bundle_with`; BD-840).
`recovery` owns `FMT-RECOVERY-1` (`RecoveryManifest`, `RecoveryReceipt`), the synthetic fixture
backup cipher, the clean-host offline restoration drill, post-cut synthetic authority
reconciliation, the v1/v2/v3 pre-N−1 archive reader family, the signed tombstone journal, and
`RestoredRetentionIndex` (production `RetentionIndex` + `ReaderIndex` feeding BD-067's `243`;
BD-652, ADR-LEDGER-03, ADR-LEDGER-06).
`forecast_registry` owns S1 `CELL-FCST` forecast & study registration (`FcstRegistry`,
`RegistrationBatch`, `ForecastView`, `FcstIndexProjection`; BD-277, BD-278, BD-279), main-side
`FMT-SNAP-1` snapshot import & witness read-join (`import_snapshot`, `snapshot`,
`first_publication`, `SnapshotIndexProjection`; BD-880), same-transaction baseline validation and
Dirac/Reference helpers (`baselines`; BD-279), `FMT-RESOLVE-1` mirrored-only outcome resolution
and `CELL-CLAIM` leaf commits via `TransformCap::leaf` (`resolve`; BD-281), `INV-FCST-6`
witness gate eligibility (`eligibility::batch_eligibility`; BD-282), `FMT-BOOTCHAIN-1` reader
and atomic bootstrap chain import (`bootchain`; BD-289), and the four canonical P-8 JSON S1 M0
forecast verb backing functions (`verbs::{register, due, resolve, ledger}`; BD-289).

Projection state lives only in memory. The framework does not write a database, persist a cache, import
previously exported state, or delete any storage. Domain-specific semantic admission, replay execution
and forecast-registry policy are separate work.

### Isolated Sim/Shadow authority recovery (`ff-wp-12-z8m.1`, `.2`)

`authority_restore` provides `AnchoredDelegationHead`, `DispatchIntent`,
`ExternalReceiverJournal` (persisted outside any restored local store), and per-principal
`LocalAckStore` snapshots with canonical SHA-256 verification. It enforces `FFOREST-REF-329`
(Shadow/Replay zero receiver sends), `308` (Real disabled, revoked head, changed plan,
unauthorized principal), `313`/`.ref313` (cap breach while preserving `ReservedUnknown`),
`324`/`.ref324` (expired quote), `331`/`.ref331` (moved epoch), and `218` (missing anchor).
Reconciliation against the independent receiver ensures copied stale roots never expand caps
or duplicate accepted effects. No live instruction is sent and no production authority is minted.

### S1 `InvestigationCase` (`FMT-INVCASE-1`) ledger automaton (BD-276)

`forecast_registry::investigation` provides `InvestigationStore` over `CELL-FCST` (`LedgerCell(3)`),
`CELL-CLAIM` (`LedgerCell(1)`), and `CasStore` with zero S1-only persisted types (`B3D-WP-08-01`).
Every transition appends one `RecordKind::Investigation` (`FMT-INVCASE-1`) record linked by `prev`.
Closes consume only BD-063 `humanact::verify` (`VerifiedHumanAct`, refusing `330`/exit 7 for
non-Human, `247`/exit 7 on unverified/mismatched acts, and `325`/exit 7 in `Real`) and require a
verified BD-068 `FMT-WITNESS-1` receipt (`HarnessVirtual` in `Sim`, `GitReceive` outside `Sim`)
before reading `Closed`. `HypothesisAdded` reads `FloorTable` (`registries/refclass.toml`),
derives the superseding catch-all claim via BD-050 `derive`, refreshes its `ClaimAssessment` via
BD-045 `assess`, and commits `RecordKind::Supersede` without editing prior claims. `Recalibrated`
commits a CAS `Correction` claim scored in a separate `Corrected` segment (refusing `181` on
`ValidationOnly` studies), `DataDefect` commits `Supersede` records, and `FalseAlarmLogged`
retains all evidence. Read APIs (`case`, `cases_for_segment`, `open_cases`) return `Anchored`
results. Real non-fixture closes remain fail-closed (`247`) until owner `human_keys.toml` rows exist.

### S1 cohort settlement, calibration certificates, regime guards, and honesty loop (BD-283, BD-284, BD-285, BD-286)

`forecast_registry::settle` commits K4 `FMT-SETTLE-2` `SettlementReceipt` records atomically with
their co-committed BD-650 `FMT-RANKAUDIT-1` `RankAudit` records as `RecordKind::Settlement` in
`CELL-FCST` (zero S1-only persisted types), enforces idempotency (`219` on divergent replay),
execution-manifest pooling checks (`229`), stale-head fencing (`238`), epoch refold verification
(`refold_epoch`, fresh epoch-1 rearm), and dry-run/confirm `score_lane`.
`forecast_registry::honesty` enforces G-FCST-4 (`guard_prospective` `228`/`NL-12`), G-FCST-5
(`guard_regime` `230`), read-time `ComputedGateEligibility` (`compute_gate_eligibility`, private
fields, no setter), `FMT-CALCERT-1` `CalibrationCertificate` commits (`Custom(2)`, `Issued` only;
`Pending`/`NotWithinTolerance` never persisted; `232` on hand-entered or unverified certificates),
`CalibrationEvidence::verified` capability minting (`ProspectiveReceipt`, unexpired unsuspended
`WithinToleranceCert`, and `Hindcast` yielding `HindcastOnly` only), and `run_honesty_loop`
connecting BD-285 settlements, BD-283 certificates, BD-276 `scan_alarms`, BD-286 K4 weights/pruning,
and BD-045 `assess` `Color::Validated` derivation.

### S1 M1 forecast leaves (`BD-285` `score`, `BD-770` `lanes`, `monitor_show`, `investigate_*`)

`forecast_registry::m1_verbs` (re-exported via `forecast_registry::verbs`) provides the six
canonical P-8 JSON S1 M1 leaf functions (`score`, `score_from_p8`, `lanes`, `monitor_show`,
`investigate_open`, `investigate_show`, `investigate_close`) stating their committed `Anchor`
and complete `WorldKind` on every answer. `lanes` reports committed `StudyRecord` design, raw
settled `n` (admission basis), labelled diagnostic `n_eff`, `n_req`, projected date (`"projected
unknown"` at zero rate), `s/SD`, `rho_limit`, archive `231` rate, and `PerSlot` span ratio,
refusing `110` on unknown `--lane` and never emitting a skill verdict. `monitor_show` returns
paginated per-unit `MonitorKey` paths across all epochs (preserving prior epochs after rearm)
with explicit `NullBasis` and `diagnostic` labels. `investigate_open` opens alarmed cases
idempotently and appends `ProbeRef`s; `investigate_show` returns the latest `FMT-INVCASE-1`
record and its `prev`-linked transition history by 64-hex `CaseId` or P-8 `MonitorKey`; and
`investigate_close` enforces Human-only (`330`/exit 7 before any write), `--dry-run`/`--confirm`
digest binding, BD-063 `VerifiedHumanAct` (`247`/`325`), and BD-048/050 catch-all floor (`490`).

### S1 protected FIA due-slot registration and outcome matching (`BD-560`)

`forecast_registry::fia_due` (`B3D-WP-08-78`, `B3D-WP-08-79`) registers candidate `Bernoulli { p }`
and `Principal::Reference` `Bernoulli { p: 1/2 }` forecasts in one atomic `CELL-FCST` transaction
over a BD-880 imported `FiaSlot` roster and witnessed `FiaRotationPin` (`Strict`, `Brier` with
`Constant(LossSpan(3/4))` and `Equal` weights, `FirstPublicationHashed`, `window = target`,
`lane = "<statecd>.fia.plot_status"`, `series = "fia.slot.<hex>"`). Enforces `222` on late witness
(`at.hi >= field_day_lo` or `>= pub_lo`), `225` on unwitnessed batches, `224` on missing reference,
`223` on forecast amendment, `239` on bare/invalid laws, and `110` on slots outside the frozen
roster (with the roster `SnapshotId` in `fix_hint`), publishing only counts and digests in
`FiaDueReceipt`. Strict first-publication matching converts unique, unambiguous status `1|2`
`FiaSlotOutcome` rows measured after witness `at.hi` into `Resolution { kind: First }` via
`CELL-CLAIM` + `CELL-FCST`.

## Public types and formats

The existing `CasStore`, `LedgerRecord`, `Frame`, `CommittedHead`, `ExpectedHead`, `CellJournal` and
`StoreOptions` APIs retain their FMT-CAS-1 and FMT-LEDGER-1 codecs. Anchors use the S0 FMT-ANCHOR-1 codec.

BD-064's projection API consists of:

- `ProjectionSource`: read-only journal and CAS access bound to one canonical base directory and complete
  `WorldKind`. It accepts caller allocation/replay limits, never storage-admission evidence.
- `CellProjection`: a deterministic reducer with an independent state per ledger cell. Bodies supplied to
  the reducer have passed full CAS verification. Reducers must be pure and state clones must be independent.
- `Projection<P>`: build, incremental advance, explicit rebuild at an older or newer anchor, query, and
  canonical export. Failed transitions leave the previous view intact.
- `Anchored<T>`: every query result includes its `Anchor` and complete `WorldKind`.
- `RecordKindIndex` / `RecordCounts`: per-cell counts by exact record kind, including distinct custom
  numbers, and the last sequence. Genesis cells have zero counts; absent cells are absent from the view.

Projection export v1 is P-8 canonical JSON with exactly `version`, `projection`, `world`, `anchor` and
`cells`. `version` is 1; `projection` is the reducer's versioned name. `cells` is an array in ascending
numeric cell order, each row containing `cell` and the reducer's canonical `state`. `RecordKindIndex` is
named `record-kinds/v1`; its state contains `last_seq` and `kinds`, ordered by FMT-LEDGER-1 kind tag and then
custom number. Each kind row contains `kind` and positive `count`; the counts sum to `last_seq`.
These are disposable derived bytes, not a new authoritative ledger format.

### Author-principal guard and `ExecutionPrincipalIndex` (BD-065)

- `RecordKind::requires_author_with`, `RecordKind::kind_name`, `parse_author_required_custom_kinds`,
  `StoreOptions::author_required_custom_kinds`, and `store::check_author_required`: enforce G-LEDGER's
  `FFOREST-REF-235` (`MissingPrincipal`, exit 3) leg for `ClaimCommit`, `Registration`, `HumanAct`, and
  every `Custom(u16)` kind declared `author_required` in its owner crate's `CONTRACT.md`, naming the
  record kind in the error and `Refusal` locator and leaving the committed head unchanged.
- `principal::ExecutionPrincipalIndex` (`execution-principals/v1`, implementing `CellProjection`):
  disposable, anchor-stating projection of `LedgerRecord.author` and optional v2 `SegmentKey` bodies
  (`query_by_principal`, `query_by_session`, `query_by_segment`, `query_all_attributable`). Exact
  `Principal` equality (including `Agent.session`) is preserved; display names are never used as keys,
  and v1 `LegacyAuthorSegment` bodies are never indexed under `SegmentKey`.

### Compute certificates, trace framing and `registries/kernels.toml` (BD-066)

- `replay::Certificate`, `CertificateDraft`, `TraceEntry`, `KernelRow`, `KernelRegistry`,
  `semantics_digest`, `build_digest`, `seed_plan_id`, `encode_trace`, `decode_trace`, `trace_root`,
  `class_cap`, `require`, `verify_stored_output`, `resolve_on_target`: re-exports BD-041's S0
  `fforest_core::kernelctl::DeterminismClass` (`Exact`, `BitwisePortable`, `DeterministicPerIsa`,
  `ThreadVariant`) without defining a second enum.
- `FMT-CERT-1` binary encoding (§12 binary rule, `u16le` version 1 prefix, fields in declaration order,
  `class` as `u8` tag 0..2; `ThreadVariant` refuses `220` in constructor and `218` in decoder).
- `registries/kernels.toml` uses `[[kernel]]` rows under the §30.6 TOML subset (non-subset TOML refuses
  `FFOREST-REF-527`; duplicate `id`/`philox`, unsorted `id`, non-Slug `id`, bad `class` spelling, or
  `cost_ns_per_unit < 1` refuses `FFOREST-REF-218`).
- `FMT-CERT-1` goldens (inputs `[0x01;32]`, `[0x02;32]`; `commit = 0c02079000000000000000000000000000000000`,
  `profile = "ieee754-det-v1"`; `toolchain = "nightly-2026-08-31"`, `target = "x86_64-unknown-linux-gnu"`,
  `exe_sha256 = [0xAA;32]`; `seed_root = [0xBB;32]`, `replicates = [0, 1, 2, 7]`; `output = [0xCC;32]`;
  trace entries `[(0, "toy-bitwise-kernel", BitwisePortable, [0x10;32]), (1, "toy-bitwise-kernel", BitwisePortable, [0x20;32])]`):
  - `SemanticsDigest` (`derive_key("FMT-CERT-1/semantics")`): `ad7fc01ffbf8730f4c929877d89bf06c33298b2010fad6325203f81d5faded9b`
  - `BuildDigest` (`derive_key("FMT-CERT-1/build")`): `267dca4bbd5e8d38f3704ee40a121c2e03e47ccb9278452fed5345bf4ad157b9`
  - `SeedPlanId` (`derive_key("FMT-CERT-1/seed-plan")`): `5e752bd8177c1da713f5493ca7447ca552b88a54d69c7b651d14778af6a1f436`
  - Trace `FMT-CAS-1` root (`FMT-CAS-1/leaf` over `u16le(1)` + entries): `d9fd1d30c7b67ca13d2b4122e2d133f335a6231170015fbd0f01a3a9003abeaf`
  - Exact (`exact-ledger-replay`, 258 B) `CertRef` (`derive_key("FMT-CERT-1")`): `49ccdc0da448f5234d96e99e6e5d53d9e8293464d9a60ac6874f5ac5d9bcd012`
    bytes: `01000200000001010101010101010101010101010101010101010101010101010101010101010202020202020202020202020202020202020202020202020202020202020202ad7fc01ffbf8730f4c929877d89bf06c33298b2010fad6325203f81d5faded9b267dca4bbd5e8d38f3704ee40a121c2e03e47ccb9278452fed5345bf4ad157b95e752bd8177c1da713f5493ca7447ca552b88a54d69c7b651d14778af6a1f43600010000001300000065786163742d6c65646765722d7265706c6179ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccd9fd1d30c7b67ca13d2b4122e2d133f335a6231170015fbd0f01a3a9003abeaf`
  - BitwisePortable (`toy-bitwise-kernel`, 257 B) `CertRef` (`derive_key("FMT-CERT-1")`): `815d55c21baab5383847365b1b04d9283538633c029db307aaf7bf10eb7ba6e2`
    bytes: `01000200000001010101010101010101010101010101010101010101010101010101010101010202020202020202020202020202020202020202020202020202020202020202ad7fc01ffbf8730f4c929877d89bf06c33298b2010fad6325203f81d5faded9b267dca4bbd5e8d38f3704ee40a121c2e03e47ccb9278452fed5345bf4ad157b95e752bd8177c1da713f5493ca7447ca552b88a54d69c7b651d14778af6a1f436010100000012000000746f792d626974776973652d6b65726e656cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccd9fd1d30c7b67ca13d2b4122e2d133f335a6231170015fbd0f01a3a9003abeaf`
  - DeterministicPerIsa (`toy-per-isa-kernel`, 257 B) `CertRef` (`derive_key("FMT-CERT-1")`): `d9f4af061c82190afbcaecf0a6ab45dc2068c6e5a07803576b1a0d0bc8df0e27`
    bytes: `01000200000001010101010101010101010101010101010101010101010101010101010101010202020202020202020202020202020202020202020202020202020202020202ad7fc01ffbf8730f4c929877d89bf06c33298b2010fad6325203f81d5faded9b267dca4bbd5e8d38f3704ee40a121c2e03e47ccb9278452fed5345bf4ad157b95e752bd8177c1da713f5493ca7447ca552b88a54d69c7b651d14778af6a1f436020100000012000000746f792d7065722d6973612d6b65726e656cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccd9fd1d30c7b67ca13d2b4122e2d133f335a6231170015fbd0f01a3a9003abeaf`

### Replay execution engine and BD-652 / BD-082 seams (BD-067)

- `replay::Availability` (`Available | Unavailable { disposition: Digest32 }`), `RetentionRecord`,
  `RetentionIndex` (production implementation owned by BD-652), `ReaderIndex` (production
  implementation owned by BD-652), and `SealedStatus` (production sealer client owned by BD-082).
- `replay::replay(cert, campaign, idx, readers, sealed)` and `replay_with_env` / `replay_in_store`:
  - Step 0 (`--campaign <CampaignId>`): dispatches solely to `SealedStatus::status(campaign)` and
    returns its canonical P-8 bytes without reading CAS, executing kernels, or touching `CELL-GYM`.
  - Steps 1–2: checks `RetentionIndex` (`243`) and `ReaderIndex` (`243`, including raw `FMT-CERT-1`
    header version before decode) before declaring `217` on absent objects; refuses `218` on any
    corrupt CAS object or trace root mismatch without repairing bytes.
  - Steps 3–6: enforces `DeterministicPerIsa` digest-only reporting on foreign targets, re-executes
    kernels in certificate order exclusively through `fforest-runtime::run_replicates` (INV-CX-1),
    compares ordered `TraceEntry` sequences and final output (`219` naming first diverging kernel
    and class, including missing or extra steps), and compares the whole `AnchorRef` (as-of time,
    anchor, optional witness).
- In-memory M0 seams (`MemoryRetentionIndex`, `MemoryReaderIndex`, `MemorySealedStatus`,
  `DirSealedStatus`) and M0 kernels (`ToyBitwiseKernel`, `ExactLedgerReplayKernel`,
  `ToyPerIsaKernel`, test-only `OneUlpDivergentKernel`), with checked-in toy golden CAS fixtures
  under `crates/fforest-ledger/tests/golden/replay/`.

### Offline ledger bundles (`FMT-BUNDLE-1`, BD-840)

- `bundle::BundleManifest` (`{ anchors, cert_roots, witness_roots, registrations }`, canonical
  P-8 `manifest.json`; `BundleId = derive_key("FMT-BUNDLE-1")` over its bytes),
  `BundleRegistration`, `BundleReport`, `EstablishedAnchor`, `RejectedWitness`, `verify_bundle`,
  and `verify_bundle_with`.
- Strictly offline and read-only (zero network imports, zero filesystem writes, never repairs
  bytes, never trusts keys carried only inside `<bundle>`).
- Checks in order: (1) canonical P-8 `manifest.json` + every `<bundle>/cas/<hex[0:2]>/<hex>` blob
  against `FMT-CAS-1/leaf` or `FMT-CAS-1/node` (`218`); (2) `FMT-ANCHOR-1` anchor round-trip
  (`218`); (3) offline `FMT-WITNESS-1` verification via BD-068's `witness::verify_offline` against
  trusted `WitnessKeys` (bad tokens/signatures/unknown keys/manifest mismatches establish no
  anchor); (4) `FMT-CERT-1` decoding, `INV-DET-2`, `registries/kernels.toml` class caps (`220`),
  and reachability of all `inputs`/`output`/`trace` CAS objects (`218`); (5) registrations via
  BD-068's `witness::gate_eligible` with `earliest_available_lo = min(TemporalStamp.available.lo)`
  over the bundle's resolving outcome claims (missing outcome claims or unanchored non-Sim
  registrations refuse `225/3`; `Sim` is exempt).

### `FMT-RECOVERY-1` and clean-host authority restoration (BD-652)

- `recovery::RecoveryManifest` (14 §12.4 fields), `RecoveryReceipt` (6 §12.4 fields),
  `SignedRecoveryManifest`, `SignedRecoveryReceipt`, `scoped_object_index_digest` (strictly
  sorted unique digests, `218` on unsorted/duplicate), `SyntheticKeypair` (generated via
  `fforest-runtime::entropy`, `KeyId = SHA-256(pub)`, confined to `fforest-ledger::recovery`
  under `FF-ED25519-00`), with distinct BLAKE3 contexts `FMT-RECOVERY-1/manifest` and
  `FMT-RECOVERY-1/receipt` and Ed25519 signing over `context || NUL || P-8 v1 bytes`.
- `FixtureCipherKey` / `fixture_encrypt` / `fixture_decrypt` (`FIXTURE-CIPHER-SYNTHETIC-ONLY-M0`,
  refusing `Real` with `325/7` and wrong key with `241/6` keeping writes closed).
- `ArchiveRecord` (v1/v2/v3 family; `read_live_archive` accepts N=3 and N−1=2, rejects v1 with
  `243`; `PinnedV1ArchiveReader` decodes v1 purely with no effect transport).
- `AuthorityJournal`, `SignedAuthorityJournal`, `ReconciledAuthority` (`Applied`/`Unknown` never
  resend; expired leases cannot authorize; revoked signing epochs stay revoked; spent α
  deduplicated by identity; outstanding reservations survive).
- `TombstoneJournal`, `SignedTombstoneJournal`, `RestoredRetentionIndex` (implements BD-067's
  `RetentionIndex` and `ReaderIndex`, populating `edition`/`rule`/`class`/`expiry`/`key_epoch`/
  `erased`, applied before reads so neither cache nor backup can resurrect an erased payload,
  feeding BD-067's `replay_with_env` for `243/3`).
- `RestoreSession::restore_offline` (never runs genesis on an empty host; `241/6` on missing CAS
  reporting world, cut, and missing digests; off-host witness trust-root recovery via BD-068's
  `verify_offline`; exclusive BD-062 `CellJournal::takeover` only on a signed, gap-free
  `RecoveryReceipt`; `RecoveryMetrics` RPO/RTO for GATE-LEDGER-01 / BD-078).

### Witness receipts (`FMT-WITNESS-1`), `GitReceive` tokens and `gate_eligible` (BD-068)

- `witness::WitnessKind` (`GitReceive = 0`, `Rfc3161Tsa = 1`, `HarnessVirtual = 2`), `WitnessReceipt`,
  `GitReceiveToken`, `WitnessKeyRow`, `WitnessKeys`, `HeadSource`, `LedgerHeadSource`, `BundledHeads`,
  `encode`, `decode`, `digest`, `head_manifest`, `verify`, `establish_anchor`, `verify_offline`,
  `gate_eligible`, `prepare_witness_record`.
- `FMT-WITNESS-1` binary encoding (§12 binary rule): `u16le` version 1, `head` (`FMT-ANCHOR-1` bytes),
  `manifest` (32 B, `derive_key("FMT-ANCHOR-1")` over `head`), `witness` (`u8` tag), `token` (`u32le` len + bytes),
  `at` (`lo` `i64le`, `hi` `i64le`, `TimeSource` `u8`, `Option<Digest32>`). `WitnessDigest` =
  `derive_key("FMT-WITNESS-1")` over receipt bytes.
- `GitReceive` token layout: `signed_bytes || ed25519_sig (64 B)`, where `signed_bytes` starts with
  `u16le(1)` followed by `(manifest: 32 B, commit_id: String, refname: String, received: i64le, key_id: Sha256)`
  with `key_id = SHA-256(ed25519_pub)` and Ed25519 signature over `FMT-WITNESS-1/git-receive\0 || signed_bytes`.
- Witness key registry (`witness_keys.toml` schema under §30.6 TOML subset; synthetic fixtures only until the owner
  supplies the real remote key and App. H.1 lists the registry): `[[key]]` rows with `remote`, `ed25519_pub` (64 hex),
  `key_id` (64 hex, checked equal to `SHA-256(ed25519_pub)` at load; mismatch refuses `218`, non-subset TOML refuses
  `527`), and `[key.added_by]` (`Principal`). No trust-on-first-use: lookup requires matching `(remote, key_id)`.
- Offline verification entry point for BD-840:
  `witness::verify_offline(bytes: &[u8], remote: &str, bundled_heads: &[Anchor], keys: &WitnessKeys) -> Result<WitnessDigest, WitnessError>`
  (zero network calls, zero ledger writes).
- Gate eligibility predicate for BD-079, BD-282, BD-840:
  `witness::gate_eligible(receipt: &WitnessReceipt, head: &Anchor, earliest_available_lo: ForestTime, world: &WorldKind, remote: &str, keys: &WitnessKeys) -> Result<(), WitnessError>`
  returns `FFOREST-REF-225` (`UnanchoredForGate`, exit 3) unless `GitReceive`, `manifest == head_manifest(head)`,
  `at.hi < earliest_available_lo`, `(remote, key_id)` is in `keys`, and the Ed25519 signature verifies; `Sim` is exempt.
- `FMT-WITNESS-1` goldens (synthetic seed `[0x42;32]`, pub `2152f8d19b791d24453242e15f2eab6cb7cffa7b6a5ed30097960e069881db12`,
  `key_id` `3097e2dee2cb4a34b53840cdb705aed71067c36f68db0e0f559c3f3fa043315f`, anchor `[(CELL_EVID, 3, [0x33;32])]`,
  manifest `e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df0`, commit `0c02079000000000000000000000000000000000`,
  ref `refs/heads/witness-evid`, received `1780000000000000` µs):
  - `GitReceive` token: `0100e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df0280000003063303230373930303030303030303030303030303030303030303030303030303030303030303017000000726566732f68656164732f7769746e6573732d657669640040b38be65206003097e2dee2cb4a34b53840cdb705aed71067c36f68db0e0f559c3f3fa043315f1696230f41b74a72965fc3d00b08f07349c3398947dc0a0d1c9b3f566724e2e30e0a483e25b3078ba960c057ba698d35f49a3136dd668ae3c32d597088419d0c`
  - `GitReceive` receipt `WitnessDigest` (`derive_key("FMT-WITNESS-1")`): `d4e6f3be25e9e64504c43e3e024e14b496e2ae4c82a638b8cc9b2860c3399be8`
    bytes: `010001000000010003000000000000003333333333333333333333333333333333333333333333333333333333333333e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df000d10000000100e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df0280000003063303230373930303030303030303030303030303030303030303030303030303030303030303017000000726566732f68656164732f7769746e6573732d657669640040b38be65206003097e2dee2cb4a34b53840cdb705aed71067c36f68db0e0f559c3f3fa043315f1696230f41b74a72965fc3d00b08f07349c3398947dc0a0d1c9b3f566724e2e30e0a483e25b3078ba960c057ba698d35f49a3136dd668ae3c32d597088419d0c0040b38be65206000040b38be65206000100`
  - `HarnessVirtual` receipt `WitnessDigest` (`derive_key("FMT-WITNESS-1")`): `4ab15503f6915a01d636df75492095b054e82f73e0108e856c718e7d36b4220b`
    bytes: `010001000000010003000000000000003333333333333333333333333333333333333333333333333333333333333333e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df002130000006c61622d7669727475616c2d7469636b2d34320040b38be65206004082c28be65206000100`

### World-kind segregation (`INV-LEDGER-5`, BD-069)

- `ledger::worlds`: sealed marker types `Sim`, `Replay`, `Shadow`, `Real` (`WorldMarker`), `Segment<W>`,
  `Ledger<W>`, `check_world_match`, `decode_segment_header_exact`, `decode_segment_raw`, `require_explicit_world`.
- Compile-time segregation: `Ledger<Real>::import_segment` accepts only `Segment<Real>`, with no conversion from
  `Segment<Sim>`, `Segment<Replay>`, or `Segment<Shadow>` (verified by `compile_fail` doctests).
- Runtime segregation: untyped segment bytes decode header/frames first (`FFOREST-REF-218` exit 8 on malformed
  bytes or out-of-range tags), then compare the full `WorldKind` (including `world`, `truth`, `as_of`, and
  `tenant`), refusing `FFOREST-REF-308` (`WorldMismatch`, exit 7) naming both worlds before any mutation. Opening
  without an explicit `WorldKind` (`open_optional(..., None, ...)` / `require_explicit_world(None)`) refuses `308`.

### G-LEDGER guard and `humanact::verify` (BD-063)

- `ledger::guard`: `check_commit_at_anchor`, `check_commit_on_disk`, `load_anchored_records`, `superseded_map`.
  Resolves `LedgerRecord.cites` strictly at the supplied `Anchor` (never wall-clock now) without decoding any
  record body, and never repairs missing or corrupt bytes in place. Refusal order: integrity (`FFOREST-REF-218`,
  exit 8), then references (`FFOREST-REF-217`, exit 6) and stale basis (`FFOREST-REF-214`, exit 6, populating
  `Refusal.stale_refs`), then expected-head fence (`FFOREST-REF-238`, exit 6).
- `humanact`: `HumanKeys::load` (parsing `registries/human_keys.toml` under §30.6 TOML subset), `HumanActBody`,
  `signing_bytes_for`, `verify`, `verify_from_cas`. `humanact::verify` is the sole permitted mint site of
  `fforest_claim::claim::assess::VerifiedHumanAct` (`xtask check-caps`). Real-world acts refuse
  `FFOREST-REF-325` (exit 7) before key lookup until OPEN-AUTH-1 closes; any other check failure refuses
  `FFOREST-REF-247` (exit 7).
- `FMT-LEDGER-1/humanact` signing-bytes golden (synthetic seed `[0x55;32]`, pub
  `c6822637c7d310ec57627be00ba259d253749f4aaf644470cffbe53a35f73242`, `key_id`
  `b4c1ece898ece24e24e601232f95c6a18971689a0dd669e6d78218537c21c389`, `scope = [0xAA;32]`, `subject = [0xBB;32]`,
  `effective = 1772323200000000` µs, `act = "approve-fixture-case"`):
  - message (`FMT-LEDGER-1/humanact\0` || P-8 `{act,effective,scope,subject}`):
    `464d542d4c45444745522d312f68756d616e616374007b22616374223a22617070726f76652d666978747572652d63617365222c22656666656374697665223a313737323332333230303030303030302c2273636f7065223a2261616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161222c227375626a656374223a2262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262227d`
  - Ed25519 signature:
    `c3db98f14ecf4190cc06ac16b3b24201d168b7331d1f0845b6c20c8c9455726f8d11d5a9692b788d2b4bcf01fdb538239624b3899f9f1de030b29089a75eb101`

### Verified gate export and addendum intake (BD-540)

- `intake`: `import_gate_export`, `import_gate_export_with`, `import_gate_addendum`, `import_all`,
  `import_all_with`, `TreeSource`, `FsTreeSource`, `MemoryTreeSource`. Re-validates `FMT-GATEREC-1`
  exports, `FMT-GATE-1` definitions against `registries/gates.toml` and `registries/hosts.toml` at the
  record's commit, `FMT-LAYERGRAPH-1` blobs for `GATE-LAYER-01`, `Cargo.lock` blobs against
  `cargo_lock_sha256`, and `FMT-GATEADD-1` addenda using S0 P-8 and BLAKE3 domains before appending to
  `CELL-EVID` idempotently.
- Permanent, never-reused `CELL-EVID` `RecordKind::Custom` numbers (B3D-WP-02b-14, B3D-WP-08-10):
  - `GateRecord`: `Custom(1001)` — body is the verified `FMT-GATEREC-1` record JSON's CAS root.
  - `GateAddendum`: `Custom(1002)` — body is the verified `FMT-GATEADD-1` addendum JSON's CAS root.

### Forecast registry, snapshot import, resolution and witness eligibility (BD-277, BD-880, BD-278, BD-279, BD-281, BD-282)

- Permanent, never-reused `CELL-FCST` `RecordKind::Custom` numbers (B3D-WP-08-51, BD-277, BD-283, BD-280):
  - `StudyRegistration`: `Custom(1)` — `author_required`; body is the canonical `FMT-STUDY-1` CAS root committed by `Principal::Human` (`330` on non-Human).
  - `CalibrationCertificate`: `Custom(2)` — body is an issued canonical `FMT-CALCERT-1` CAS root (`Pending`/`NotWithinTolerance` are recomputed, never persisted).
  - `ForecasterRegistration`: `Custom(3)` — body is the canonical `FMT-FORECASTER-1` CAS root citing its CAS-stored `PoolingRuleDoc` (`BD-280`, `forecast_registry::segments`).
- `forecast_registry::segments` (`BD-280`): `register_forecaster`, `load_forecaster`, `register_with_manifest`, `pool_forecasts`, `require_registered` (minting unforgeable `Registered` token, `221` on unregistered outputs, `229` on mismatched/legacy pooling).
- `forecast_registry`: `FcstRegistry`, `RegistrationBatch` (deliberately no `recorded` field), `ForecastView` (private `gate_eligible`, no setter), `FcstIndexProjection` (BD-064 disposable projection), `prior_cap` (sole Elicited leaf mint via `TransformCap::leaf`), `amend_forecast` (`223`), `scored_candidate` (`221` on bare `ForecastRecord` without `StudyRecord`).
- `forecast_registry::snapshot_import`: `StagedSnapshotBundle`, `ImportOutcome`, `SnapshotReadView`, `ImportedSnapshot`, `WitnessSubmitter`, `WitnessOutage`, `LocalGitReceiveSubmitter`, `import_snapshot`, `snapshot`, `first_publication`, `SnapshotIndexProjection`. Check order: `218` (malformed P-8, `witness != null`, blob SHA-256 mismatch) → `330` (non-`Human` or role != `fforest-mirror`) → `258` (unpinned `SnapshotId` or unregistered `source`) → dedupe by `SnapshotId` → append `RecordKind::SnapshotImport` → optional witness submit. Read-join returns `witness: Some(digest)` from the first verified covering `WitnessReceipt` without mutating the `SnapshotImport` record.
- `forecast_registry::baselines`: `check_same_tx_baselines` (INV-FCST-4, `224` on missing/external/non-pairable baseline), `build_persistence_dirac`, `build_seasonal_naive_dirac`, `store_reference_basis`.
- `forecast_registry::resolve`: `SnapshotOutcomeRow`, `SnapshotPayload`, `ResolveReport`, `resolve` (compile-time no outcome-value parameter, §10.9), `resolve_observed`, `verify_outcome_claim_origin` (`256`), `auction_status_table`, `load_question_resolutions`. Resolves solely from mirrored `SnapshotImport` records under the forecast's frozen `OutcomeVintageRule`, commits outcome `ClaimCommit` to `CELL-CLAIM` via `TransformCap::leaf` preserving `First`'s `published` as `TemporalStamp.available`, and commits `Restated(k)` records while returning `FFOREST-REF-270` (`stale_refs` + mirror-role `requires_input`).
- `forecast_registry::eligibility`: `Eligibility` (`Eligible`, `Exempt`, `Ineligible`), `BatchEligibilityReport`, `InfoSetSnapshots`, `batch_eligibility` (reusing BD-068's `witness::gate_eligible` and `witness::gate_eligible_for_manifest`, enforcing `225` on missing/late/tampered/overlapping receipts, `info_set` input-cut violations, outcome-cut violations, `Replay` batches, and exempting `Sim`).
- `forecast_registry::bootchain` (BD-289): `BootLine`, `BootBody`, `BootRecord`, `BootReceipt`, `BootRegistrationBinding`, `ArchiveInputs`, `IdMappingRow`, `verify_archive_drill`, `line_digest`, `info_set_digest`, `receipt_info_sets_digest`, `bootreceipt_manifest`, `encode_boot_line`, `decode_boot_line`, `import`, `import_observed` (enforcing `218` on noncanonical/gap/broken-prev/rehash/bad-signature/archive-mismatch with zero commits, `225` on INV-FCST-1 or unsnapshotted info-sets retaining bytes in CAS, `224` on cross-batch baselines, and atomic one-tx-per-batch commits keeping original `BootReceipt.at` bounds).
- `forecast_registry::verbs` (BD-289): canonical P-8 JSON S1 leaf functions `register`, `due`, `resolve`, `ledger`, plus `commit_study_json`, `resolve_confirm_digest`, and typed CLI parsers/sidecars.
- `forecast_registry::bootchain::ArchiveInputs::load` reads the frozen IDs, each named stream CSV
  and the BD-115 capture array before the owner command opens the store. With an ID table,
  `verify_archive_drill` requires the exact stream population and checks every citation.
  Import checks the forecast resolver, lane and region together against a single frozen row
  before committing any registrations. These checks do not compute retrospective scores.
- `forecast_registry::inputs::retain_info_set` publishes the canonical sorted, unique SHA-256 list under
  `info/<FMT-BOOTCHAIN-1 digest>.json`. Read joins verify the digest and resolve each member against the
  pre-registration import prefix. Even an empty list (`[]`) must be explicitly retained under `info/<hex>.json`
  rather than implicitly trusted when absent from the store. Missing membership denies eligibility with 225
  and conflicting bytes refuse 218. A caller-supplied map cannot confer eligibility.
- `forecast_registry` separates clock provenance (`ClockProvenance`: `UninitializedEpoch`, `SimHarness`,
  `FixtureOverride`, `AdmittedLedger`) via `admit_ledger_clock`, `set_fixture_clock`, `clock_provenance`,
  `is_epoch_uninitialized`, and `is_uninitialized_epoch_bounds`. Non-Sim registration writes refuse `222` on an
  uninitialized `EPOCH` clock (`receipt: None`); `admit_ledger_clock` rejects unreceipted `Mirror`/`Witness`
  claims in non-Sim worlds (`218`); and read-time eligibility excludes any non-Sim ordinary registration whose
  committed `recorded` bounds are uninitialized `EPOCH` with `receipt: None` (`225`), even if a later witness
  arrives. `fill_from_study_with_correction` and `verbs::register_with_correction` bind `CorrectionTag` alongside
  `FMT-FORECASTER-1` procedure digests.
- Bootstrap input checks use the first covering receipt. A missing release, multiple releases with
  the same SHA-256 before registration, or publication or fetch after that receipt yields 225.
  An exact retry uses the original registration sequence. The importer and eligibility read verify
  the referenced publisher bytes against their CAS root and SHA-256. A failed read or mismatch
  returns 218. The publisher read limit is 64 MiB per file.
- CLI carries use witnessed, matching historical observations at the study cut. The CAS basis records
  series, product, cadence, unit basis, eligible revision IDs, selected snapshot and vintage. A reference
  needs a witnessed FMT-FCST-2 publication for the named institution and question. The publication's
  SnapshotId binds its procedure. An absent or ambiguous comparator refuses 224.
- Registration hashes prospective basis bytes before storage. On writable admission, supplied canonical
  questions are retained under `questions/<QuestionId>.json` before append. Reads validate their identities
  and can fall back to the legacy question list. A crash can leave unreferenced inputs. Readers never
  treat these as registrations. Unproven auction chronology yields null deadline and overdue fields.
- Registration previews, retries and bootstrap imports check question identities and reject conflicting
  bytes with 218. Bootstrap import checks all supplied question bindings used by the chain before its
  first batch. Omission of a caller map leaves the target and timing checks in force for questions
  recovered from the journal or legacy list. Low-level batches can still lack metadata for a new ID.
- First publication checks releases from the same source in order of publication lower bound and
  SnapshotId. It verifies the stored publisher bytes against the snapshot SHA-256 up to and including
  the first covering release. An unverifiable candidate refuses 218. A later damaged publisher file
  cannot move an established earlier cutoff. A repeat import verifies the stored bytes before
  returning or requesting a witness.
- Resolution preview and commit validate the same selected outcome and pending revisions. A row
  must have a mirror origin and measure the registered quantity with the same method and bases.
  A mismatch refuses 256 before either journal changes. Baseline selection applies this check to
  historical rows and keeps its missing-baseline refusal 224. A missing
  value or redacted row refuses 258. Conflicting rows for the same series and interval refuse 218.
  Retries reuse the original claim and resolution, including a `Void`. Each new resolution cites
  its own claim records. A scored `Restated(k)` settles the question in both due and ledger.
  An unreadable committed resolution refuses 218 on these reads and on retry. Eligibility also
  refuses 218 when the outcome check needs an unreadable study or resolution.
- Replay the scoring rule against imports preceding the question's first resolution in
  `CELL-FCST`. Later imports of the same release cannot change the chosen snapshot or its
  availability. Each new publisher SHA-256 gets one restatement, even if published earlier.
  Preserve assigned ordinals and order new arrivals together by publication time and snapshot ID.
  A retry includes void revisions in journal order and verifies the publisher bytes and
  claim evidence of each reported revision. Missing evidence refuses 218 before any append.
  Registration and eligibility still consider the earliest publication known at read time.
- The caller's eligibility cutoff may only tighten the deadline. Check every connected
  registration against its strict target start where applicable and the earliest known
  publication. Use the first verified covering receipt in journal order. A corrected
  receipt cannot replace a bootstrap batch's bound receipt. Compare input and outcome
  SHA-256 values across snapshot IDs for the question and its study's evaluation roster.
- Follow candidate and baseline links in both directions, including through a second
  baseline. Use the first linked sequence for the input cut and the last for witness
  coverage. A command evaluates each group against the same captured journal prefix.
  A bootstrap group retains its batch number and original receipt digest.
- Within a consecutive run of ordinary registrations at one epoch and recorded time,
  a candidate refers to the latest preceding copy of each baseline, or the first
  following copy if none precedes it. Ordinary records have no transaction identifier.
  Older candidate-first batches that reused a baseline in such a run are ambiguous
  and follow this same rule. New writes move only those ambiguous baselines to the
  front. Returned IDs stay in caller order. Lookup by ID keeps its first occurrence.

### M0 ledger CLI backing functions (BD-070)

- `humanact::UnsignedHumanActBody` (`ledger.act.body.v1`), `CellJournal::append_verified_human_act`
  (accepting `RecordKind::HumanAct` solely when authenticated by a `VerifiedHumanAct` matching the
  record's digest and author), and `verbs`: `head_json`, `verify_json` (listing verified body and
  certificate digests for `id_discovery`), `cas_get_json`, `cas_verify_json`, `cert_show_json`,
  `anchor_json` (role-gated by `ledger:operator` / `fforest-ledger-operator` -> `330`),
  `act_digest_json` (unbound), and `act_commit_json` (`--cell` required and non-`CELL-GYM` -> `110`
  at `arg.--cell`; `--dry-run`; verified via `humanact::verify` -> `247` / Real `325`).

`CasStore::open` does not create files, including when its base is absent.
`verify`, `verify_tree`, `get` and `reachable` verify FMT-CAS-1 hashes and framing
without locks, writes, fsync or repairs. `verify_tree` returns both `CasObject`
and the unique node/leaf closure in `fforest_core::cas::VerifiedTree`.

`CellJournal::open` requires an existing base and acquires no writer epoch.
Default `StoreOptions` are read-only. `head`, `records` and `records_through`
validate the committed record chain; they do not attest the bodies in CAS.
`verify` additionally verifies every committed body, every explicit citation,
transitively cited records in other registered cells, and all reachable CAS
nodes and leaves. Its `CellVerification` reports the captured head, this cell's
record count, the count of additional dependency records, distinct CAS roots,
distinct CAS objects, and the sum of distinct roots' payload lengths. That last
sum is logical payload size, not physical storage usage.

`CellJournal::stored_world(base, cell)` reads exact world metadata from the
first committed segment after validating the head. It returns `None` for a
cell with no committed records. It never adopts an orphan's world, and reads
only the framed header under a 1 MiB operational budget. Discovery does not
validate the records: callers open the exact returned world and then use the
chain/integrity APIs. Sim truth commitments and Replay as-of time, anchor and
witness are preserved instead of reconstructing them from a display selector.

## Invariants and guards

The journal's committed head remains the visibility boundary. A projection validates every requested
cell/sequence/digest against the retained journal before reducing records. The journal reader verifies the
record chain, frames, world and epoch progression. An incremental advance must retain every previous cell
without lowering its sequence, and the previous digest must still match that prefix of the new history.
It rechecks retained CAS bodies as well as new inputs. Repeated advance to an unchanged anchor is idempotent;
an epoch-only writer takeover does not change derived state.

Reducers see each cell in ascending sequence order, independently of other cells. Cross-cell queries combine
completed states in ascending cell order; no wall-clock total order is invented. This preserves byte equality
between incremental reduction and scratch rebuild even when a lower-numbered cell advances later.

All candidate states are canonicalized before publishing state and anchor together. Dropping a projection
discards only its memory. Projection query answers are never consulted on a ledger commit path as truth.

Read-only verification runs on unadmitted and read-only filesystems. It never
creates `ledger/`, `cas/`, `writer.lock` or `orphans/`, touches a head, truncates
an orphan, or re-establishes durability with fsync. Bytes above the captured
committed head remain uncommitted and untouched. Complete explicit dependency
closure is required; unreferenced CAS objects are outside the check.

Write operations require a recorded storage model that matches the observed mounts, and a nonzero evidence
reference: ext4 on Linux x86_64 or APFS on Apple silicon macOS. Other platforms, other filesystems and read-only
mounts remain read-only. Each sync is `File::sync_all`, which on macOS is `fcntl(F_FULLFSYNC)`; re-establishing
many existing CAS objects there pushes each with `fsync` and flushes the volume once before returning. Publication
uses the permanent cell `writer.lock`, expected-head fencing, durable CAS,
synced frames, atomic head rename and directory sync. An interrupted write
quarantines its handle until local recovery. Immutable retries look up already
committed record identities before appending. `CELL_GYM` and HumanAct writes
remain unavailable pending their dedicated sealer and signature paths.

Local recovery archives orphan bytes before truncation. An orphan filename is
the lowercase BLAKE3 derive-key digest under `FMT-LEDGER-1/orphan`, followed by
`.tail`; these bytes are retained read-only. Local recovery is not the signed,
multi-cell authority reconciliation specified by FMT-RECOVERY-1.

## Refusals

Retained-history errors preserve the journal's refusal codes, including 217 for missing anchor records and
218 for digest/format mismatches. Corrupt or missing CAS input preserves the CAS error. Resource budgets
exit 4 without being mislabeled as corruption. Invalid advance direction, source mismatch and reducer
failures are explicit projection API errors, not invented catalogue refusals.

Corrupt or missing committed content, malformed headers, wrong worlds and
digest mismatches return FFOREST-REF-218 / exit 8. New unresolved commit
citations return FFOREST-REF-217 / exit 6; citations superseded at the anchor
return FFOREST-REF-214 / exit 6 with `stale_refs` naming the superseded
dependency; stale heads return FFOREST-REF-238 / exit 6. Unverified HumanAct
records return FFOREST-REF-247 / exit 7, and Real-world HumanActs return
FFOREST-REF-325 / exit 7 until OPEN-AUTH-1 closes. Callers outside `fforest-ledger-operator`
attempting `ledger anchor` return FFOREST-REF-330 / exit 7 with zero writes. Rejected gate export or
addendum intake returns FFOREST-REF-240 / exit 8 with nothing appended. Insufficient
determinism class, ThreadVariant certification, unlisted kernels, or class-cap
violations return FFOREST-REF-220 / exit 3; unwitnessed or gate-ineligible non-Sim
receipts (including `HarnessVirtual`, unadmitted `Rfc3161Tsa`, `at.hi >= earliest_available_lo`,
or unknown witness remote/key) return FFOREST-REF-225 / exit 3; cross-world
segment merges and missing explicit `WorldKind` (implicit Real) return
FFOREST-REF-308 / exit 7; TOML outside the §30.6 subset in
`registries/kernels.toml` or witness key registries returns FFOREST-REF-527 / exit 8. Unsupported
write storage and uncertain durability return 245 / exit 5. Caller allocation
and world-discovery budgets return exit 4 without inventing a corruption code.
Other storage and codec refusals preserve their registered codes and exits.

## No claims

This work does not close M0, BD-064's complete acceptance evidence, or GATE-LEDGER-01. Read-only fixtures
exercise the real reader/projection path on any filesystem; they do not admit a filesystem for production
writes. Positive writer tests require an admitted fixture: ext4 on Linux x86_64 or APFS on Apple silicon macOS. No
crash or remount has been tested on either filesystem; BD-651 owns those fixtures and the storage-model record.

Projections do not authenticate an external witness, establish wall-clock truth, supply cross-cell atomic
snapshots, validate application-specific CAS body meaning, or replace domain admission guards. A caller
supplies the anchor to be examined. `max_records` bounds its requested record count; the existing journal
reader also scans later committed history when validating an older prefix. Per-record and CAS-payload
allocation budgets remain enforced. A reducer's own state-size and computation budget are its responsibility.

Integrity summaries prove the retained explicit bytes checked by the API;
they do not prove provenance completeness, real-remote witness custody, HumanAct
signatures, calibration, accepted authority history or permission to execute
an effect. Witness key fixtures are synthetic only until the owner supplies the
real remote key (and App. H.1 / allowlist admit the production witness key file),
and non-Real Ed25519 uses an internal RFC 8032 std implementation until the owner
pins `FF-ED25519-00` in `franken-stack.lock`. No successful read or local recovery
opens Real operation.

## Stack, lifts and analogues

Std-only S1 code consuming S0 identifiers, canonical JSON, time, refusal metadata, CAS/hash framing,
K0 `fforest-claim` (`VerifiedHumanAct`, capability-gated to `fforest-ledger::humanact`; `TransformCap::leaf`,
capability-gated to `fforest-ledger`), and
K4 `fforest-verify::{forecast, scores}` (`SegmentKey`, `StoredSegment`, `ForecastRecord`, `StudyRecord`,
`Resolution`, `ScoringRule`, `counts`, `pairable`; §31.5 permits S1 -> K0..K4).
No new external dependency, runtime, clock, random generator, thread or process is introduced.

## Verbs and gates

No new CLI verb or gate receipt is claimed. `cargo test -p fforest-ledger projection::` runs the projection
checks, including rebuild equality, order-sensitive multi-cell batch splits, historical queries, epoch-only
takeover, invalid anchors, retained-prefix replacement, CAS loss, resource limits, failure atomicity and
proof that dropping a view leaves ledger/CAS files unchanged.

Library work supports BD-060/061/062, the retained-anchor part of BD-064 and
read-only checks for BD-070. Unit regressions cover offline exports without
writer locks, cross-cell transitive corruption, missing retained records,
unchanged orphan bytes, resource limits and all four world-header goldens.
The independent power-loss/remount and authority-recovery gates remain open.

## Split or retirement

No split planned through M4 (§31.4).
