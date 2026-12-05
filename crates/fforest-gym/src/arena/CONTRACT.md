# fforest-gym::arena contract

Status: M0 arena implementation complete (BD-080 layout, BD-081 socket protocol, BD-082 `CELL-GYM` 0600 & in-service sealed replay, BD-083 separation probe `arena::probe`, BD-084 type seal `arena::seal`, BD-085 toy deterministic world & four planted canaries `arena::toy`). Version: M0 toy sealer. Determinism: keyed BLAKE3 derivation, RFC 8032 Ed25519 signing, and `BitwisePortable` toy kernel certified under `FMT-CERT-1`.

## Purpose, layer, closure and unlock

Boundary module of `fforest-gym` (§31.6) owning the arena and its in-process type seal (`arena::seal`, re-exported as `fforest-gym::seal`, B3D-WP-02b-02). Layer: E orchestration (§31.5). Closure: main. Unlocked at M0.

## Ownership and exclusions

Owns the arena-private in-process type seal (`SealKey` and `SealedTruth<T>` whose `mint` and `open` carry `pub(in crate::arena)` visibility), sealer host layout and `sealer_principals.toml` validation (`arena::layout`), pure-Rust RFC 8032 Ed25519 campaign/attestation signing (`arena::crypto`), the BD-085 toy deterministic world (`toy-bitwise-kernel`) and four 0600 planted canaries (`arena::toy`), the BD-081/082 socket protocol (`0..=4`), `CELL-GYM` 0600 persistence, in-service sealed replay (`arena::protocol`), and the BD-083 P1–P5 separation probe and confirmation guard (`arena::probe`). Does not own K4 wire codecs (`fforest-gym::wire`, BD-865) or OS kernel credential/entropy/clock primitives (`fforest-runtime`, S1).

## Public types and formats

`fforest-gym::arena::seal` (re-exported at `fforest-gym::seal`) exposes two opaque types:
- `SealKey`: 32-byte private tuple struct with no public constructor, no `Default`/`Clone`/`Copy`, no byte accessor, redacted `Debug` (`SealKey(<redacted>)`), and safe `#![forbid(unsafe_code)]` zeroizing `Drop`.
- `SealedTruth<T>`: private-field wrapper (`inner`, `key_tag`, `_seal`) with redacted `Debug` (`SealedTruth(<redacted>)`). `mint` and `open` are `pub(in crate::arena)` and verify the 32-byte key commitment tag in constant time.

No public function in `fforest-gym` returns `SealKey`, `SealedTruth<T>`, or raw seed material, and no public constructor takes a seed to produce sealed truth.

## Invariants and guards

- Five `compile_fail` doctests in `arena/seal.rs` (each paired with a compiling positive twin) prove outside code cannot construct `SealKey`, call `SealedTruth::mint`, write a `SealedTruth` struct literal, call `.open(&key)`, or invoke a public `seed_root()` accessor.
- Same-seed and neighbour-seed intrusion tests (`same_seed_intrusion_fails`, `neighbour_seed_intrusion_fails`) prove knowing a public seed `s` (or `s±1` or public `Opened.seed_root` commitment) never recovers arena-derived truth without the secret `SealKey`.
- Wire non-leak unit and property tests (`quote_receipt_bytes_carry_no_secret`, `prop_no_secret_in_wire`) prove §12 binary `Quote`, `ConfirmationRequest`, `Receipt`, `TranscriptEntry`, `TranscriptHead`, and socket frames carry neither `SealKey` nor sealed inner bytes.
- Layer discipline: `fforest-gym::arena::seal` is layer E; no K4 module (including `fforest-gym::wire`) names `SealKey`.

## Refusals

This in-process type seal enforces privacy at compile time (`pub(in crate::arena)`) and returns `None` on wrong-key open inside the arena. Wire-level integrity and agent-boundary refusals (`FFOREST-REF-218`, `FFOREST-REF-621`) belong to `wire` and the sealer protocol.

## No claims

A Rust type seal is an in-process developer guard against accidental forestry-code misuse, **not** an adversarial security boundary against code with debugger access or `unsafe` in the same process (ADR-GYM-04). Real adversarial isolation requires the separate-OS-user `fforest-sealer` process (INV-P1, BD-080) and GATE-SEAL-01 probes.

## Stack, lifts and analogues

Uses `fforest-core`, `fforest-claim`, `fforest-ledger` (`CELL-GYM`, `CasStore`, BD-067 `replay`), `fforest-runtime` (Unix sockets, peer credentials, OS entropy, wall clock), and K4 `fforest-gym::wire`. Zero external dependencies, `#![forbid(unsafe_code)]`.

## Verbs and gates

Serves no CLI verb. Tested by `cargo test --doc -p fforest-gym`, `cargo test -p fforest-gym --lib -- seal::`, `e2e/seal_doc.sh`, and `xtask check-layers`. Feeds `GATE-SEAL-01` (`compile_fail green`).

## Split or retirement

At M2 this boundary splits (§31.4); move this contract with the parts.
