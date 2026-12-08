# OPEN-SUB-RIDER — Pinned Dependency Licence Rider Log (App. F.1, §30.7, D-14)

**Status:** Conservative default (`Pending`). This file records the §30.7 default pending an
explicit legal reading from the owner (`LICENSE:3`). It does not alter rider bytes, interpret the
law, or approve any distribution target (`registries/distribution_targets.toml` stays empty under
`G-RIDER` / `BD-015`, refusing `FFOREST-REF-269` exit 7 on unapproved release targets).

## Rationale

- Nine pinned workspace repositories share the 73-line `LICENSE` file (SHA-256
  `32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509`).
- The 51-line rider slice (`asupersync v0.7.0`, `LICENSE:12–62` including LF bytes) has pinned
  SHA-256 `f96c1ed70c33ff04100c64c15be59c886a39fd3c2b4ea0bef3f886c587e60053` (matching
  `crates/xtask/src/deny.rs::RIDER_SHA256`).
- Open question (`ADR-SUB-09`, `§30.12`, `§39.2`): how the rider "use" clause (`LICENSE:34–39`,
  including automated evaluation) applies to the agent-operated gym and any future distribution.
- Conservative M0 default while `Pending`: rider unmodified; no external distribution; releases
  restricted strictly to allowlisted targets in `registries/distribution_targets.toml` (empty by
  default). Due at M0 (`doctor` reports it open); not an M0 exit gate.

```toml
open_id = "OPEN-SUB-RIDER"
owner = "owner (LICENSE:3)"
due = "M0"
decision = "Pending"
scope = "asupersync v0.7.0 and shared-LICENSE pinned dependencies (LICENSE:12-62 rider): agent-operated gym and distribution; rider unmodified, releases only to allowlisted targets in registries/distribution_targets.toml (empty by default)"
evidence_sha256 = "f96c1ed70c33ff04100c64c15be59c886a39fd3c2b4ea0bef3f886c587e60053"
```
