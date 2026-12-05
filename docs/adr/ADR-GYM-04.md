# ADR-GYM-04: `fforest-sealer` as a binary target of `fforest-gym`

Status: decided (BD-080, LEAD DECISION B3D-WP-02b-05). Source: plan §27.3, §27.7, §12.3 ADR-LEDGER-04, §31.5, spine §S9 & §S11 (`INV-P1`). Enforced by `xtask check-allowlist` (GATE-SCOPE-01), `xtask check-layers` (GATE-LAYER-01), and `xtask check-contracts` (GATE-CONTRACT-01).

## Decision

`fforest-sealer` is declared as a `[[bin]]` target of `fforest-gym` (`crates/fforest-gym/src/bin/fforest-sealer.rs`) rather than a separate twelfth workspace crate. The main workspace stays at 11 crates (cap 12, GATE-SCOPE-01).

- **Layer mapping (§31.5 / `registries/layers.toml`):** `fforest-gym::fforest-sealer` and `fforest-gym::arena` (including `arena::seal`, `arena::probe`, `peer`, `millkey`) sit in layer **E** ("may depend on S1, K, S0"); pure gym kernel modules (`env`, `policy`, `gen`, `baselines`, `score`, `wire`) stay in layer **K4** ("never S1").
- **Binary isolation boundary:** The `fforest-sealer` binary links the `fforest-gym` library and calls only public `fforest_gym::arena` and `fforest_gym::peer` entry points (B3D-WP-02b-02). Security rests on the OS process and UID boundary (`fforest-sealer` OS user, 0700 store and scratch, 0600 `CELL-GYM` files, 0660 client-group socket), never on Rust visibility alone (C015, C081, C082).
- **Host layout (B3D-WP-02b-05):**
  - Service user and group: `fforest-sealer`
  - Authorized client group: `fforest-sealer-clients`
  - Unprivileged attack-test account: `fforest-agent-test`
  - Linux store/scratch (0700): `/var/lib/fforest-sealer/{store,scratch}`; socket dir: `/run/fforest-sealer/sock/`
  - macOS store/scratch (0700): `/usr/local/var/fforest-sealer/{store,scratch}`; socket dir: `/usr/local/var/run/fforest-sealer/sock/`
  - Provisioning script: `scripts/host/sealer-user.sh` (`--dry-run` prints OS-specific commands without modifying the host).
- **OS credential, listener, entropy, and clock boundary:** Until the owner pins `nix` for `fforest-gym::peer` at M0 freeze, `fforest-gym::peer` delegates to narrow safe `fforest-runtime` (S1) APIs (`own_uid`, `peer_uid`, `UnixListener`, `UnixStream`, `entropy`, `wall_clock`) backed by the admitted `asupersync =0.7.0` (`FF-AS-00`) lock closure with `#![forbid(unsafe_code)]` across every forestry crate.

## Why

- **Process-and-secret boundary from M0:** A type-level seal (`SealedTruth<T>`) alone cannot defend against shell/debugger/file-read attacks under the same OS user (C015, C082). Running `fforest-sealer` as its own OS user provides kernel-enforced filesystem, `CELL-GYM`, memory, and socket-peer isolation.
- **Scope discipline (ADR-SCOPE-02, spine §S9):** Keeping `fforest-sealer` as a binary target of `fforest-gym` avoids spending the twelfth main-workspace crate slot prematurely while `xtask check-layers` still enforces the E vs K4 boundary at module granularity.

## Rejected

- **Adding a separate `fforest-sealer` crate in M0:** Consumes slot 12 of the main workspace crate cap without earning an independent compilation or deployment boundary beyond `fforest-gym`'s `[[bin]]` target.
- **Type seal alone (`SealedTruth<T>` without separate OS process/user):** Leaves seeds, truth files, canaries, and `CELL-GYM` readable by any process under the agent OS account (`INV-P1` violation).
- **Naming the binary `fforestd`:** Rejected by lead ruling; `fforestd` stays reserved for an optional future daemon.
