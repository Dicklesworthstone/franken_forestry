# fforest-ledger contract

Status: implemented foundations with formal §0.4 acceptance pending. Version: FMT-CAS-1,
FMT-LEDGER-1 and projection export v1. Determinism: exact integer, hash and canonical-byte operations.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): ledger, CAS, segmentation, forecast registry. Layer: S1 state/runtime (§31.5). Closure: main. Unlocked at M0.

## Ownership and exclusions

`cas` owns local content-addressed storage. `ledger` owns versioned records, frames, committed heads,
single-cell journals, expected-head fencing, retained-anchor validation and orphan recovery.
`projection` owns disposable views built from the retained journal and verified CAS bodies.

Projection state lives only in memory. The framework does not write a database, persist a cache, import
previously exported state, or delete any storage. Domain-specific semantic admission, signature verification,
witnesses, certificates and forecast-registry policy are separate work.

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

## Refusals

Retained-history errors preserve the journal's refusal codes, including 217 for missing anchor records and
218 for digest/format mismatches. Corrupt or missing CAS input preserves the CAS error. Resource budgets
exit 4 without being mislabeled as corruption. Invalid advance direction, source mismatch and reducer
failures are explicit projection API errors, not invented catalogue refusals.

## No claims

This work does not close M0, BD-064's complete acceptance evidence, or GATE-LEDGER-01. Read-only fixtures
exercise the real reader/projection path on any filesystem; they do not admit a filesystem for production
writes. Existing positive writer tests require the admitted ext4 Linux x86_64 fixture.

Projections do not authenticate an external witness, establish wall-clock truth, supply cross-cell atomic
snapshots, validate application-specific CAS body meaning, or replace domain admission guards. A caller
supplies the anchor to be examined. `max_records` bounds its requested record count; the existing journal
reader also scans later committed history when validating an older prefix. Per-record and CAS-payload
allocation budgets remain enforced. A reducer's own state-size and computation budget are its responsibility.

## Stack, lifts and analogues

Std-only S1 code consuming S0 identifiers, canonical JSON, time, refusal metadata and CAS/hash framing.
No new external dependency, runtime, clock, random generator, thread or process is introduced.

## Verbs and gates

No new CLI verb or gate receipt is claimed. `cargo test -p fforest-ledger projection::` runs the projection
checks, including rebuild equality, order-sensitive multi-cell batch splits, historical queries, epoch-only
takeover, invalid anchors, retained-prefix replacement, CAS loss, resource limits, failure atomicity and
proof that dropping a view leaves ledger/CAS files unchanged.

## Split or retirement

No split planned through M4 (§31.4).
