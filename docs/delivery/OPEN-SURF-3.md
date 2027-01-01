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

- `tests/agent/templates/set.json` BLAKE3 (set digest): `fca64555959a697c22affd8a8174dcdf98b8e276f81b30f414fe90ac99119597`
- `tests/agent/templates/set.json` SHA-256: `aed41f48e72d7b89cca9c1145c8b095150dd98e7c918d7c6f5cdd7ae47edca6c`
- `JT-M1-GYM`: BLAKE3 `f0ebf9d0f51879b0d6e805242db1fcc4788e4a14531617cc57ca315d54c5c98a` (world_seed=`seed:jt-m1-gym:v1:0x47594d01`)
- `JT-M1-ORIENT`: BLAKE3 `3032f581a8d7373092aac03590ece7405d386de8670201761720c7b397e7615d` (world_seed=`seed:jt-m1-orient:v1:0x4f5249454e5401`)
- `JT-M1-WEDGE`: BLAKE3 `14e23b4863bf2adb7d9f06db4001f1805988c65b1f5a5309d491974a3b48eaef` (world_seed=`seed:jt-m1-wedge:v1:0x574544474501`)

## Decision block (`FMT-ORALIC-1`)

```toml
open_id = "OPEN-SURF-3"
owner = "surface lead"
due = "M1"
decision = "Cleared"
scope = "M1 GATE-AGENT-01 template set (JT-M1-ORIENT, JT-M1-GYM, JT-M1-WEDGE; WP-09 split seal per B3D-WP-09-37)"
evidence_sha256 = "aed41f48e72d7b89cca9c1145c8b095150dd98e7c918d7c6f5cdd7ae47edca6c"
```
