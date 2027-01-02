# OPEN-SURF-3 — Seal GATE-AGENT-01 fixture and seed digests (§29.12)

This decision entry seals the M1 `GATE-AGENT-01` frozen task template set
(`JT-M1-ORIENT`, `JT-M1-GYM`, `JT-M1-WEDGE`) and their world/fixture seeds before
any agent family is sampled (`BD-313`, `B3D-WP-09-36`, `B3D-WP-09-37`).

Under `B3D-WP-09-37`, this WP-09 seal fixes `argv`, `role`, `fault_schedule`,
`exit`, `refusal`, and `fix_cmd`/`required_role` across all three M1 templates, plus
`state_digest` and `receipt_digest` for all verbs already present at M0. `BD-346` will
append its sealed addendum digest for downstream M1 verbs (`world open --sim`, `gym *`,
`decision whatif`, `value lev`) before sampling.

## Sealed template and seed digests

- `tests/agent/templates/set.json` BLAKE3 (set digest): `ce8d262a7845b1141e9ae089f7f1cd2b4a5709afc47e2df9a07b98472d2ee68f`
- `tests/agent/templates/set.json` SHA-256: `33f4301267b94cfb17cf803cf6be297b102e2ed82ff18cc1d94d158deb06689f`
- `JT-M1-GYM`: BLAKE3 `f0ebf9d0f51879b0d6e805242db1fcc4788e4a14531617cc57ca315d54c5c98a` (world_seed=`seed:jt-m1-gym:v1:0x47594d01`)
- `JT-M1-ORIENT`: BLAKE3 `b601dce12609178cfee762a1d09720ddb38e2e53f2d55f242c99db015a298a9a` (world_seed=`seed:jt-m1-orient:v1:0x4f5249454e5401`)
- `JT-M1-WEDGE`: BLAKE3 `1c2ff6465cb22dd6950546b47fdc2ceef3fcccc833a3b20f7ff508bf04441ffe` (world_seed=`seed:jt-m1-wedge:v1:0x574544474501`)

## Decision block (`FMT-ORALIC-1`)

```toml
open_id = "OPEN-SURF-3"
owner = "surface lead"
due = "M1"
decision = "Cleared"
scope = "M1 GATE-AGENT-01 template set (JT-M1-ORIENT, JT-M1-GYM, JT-M1-WEDGE; WP-09 split seal per B3D-WP-09-37)"
evidence_sha256 = "33f4301267b94cfb17cf803cf6be297b102e2ed82ff18cc1d94d158deb06689f"
```
