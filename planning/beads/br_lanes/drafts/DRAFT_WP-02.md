# DRAFT WP-02: B3 decisions for WP-02a and WP-02b

This draft decides `B3_DECISIONS_WP-02a.tsv` (B3D-WP-02a-01..28, BD-060..077) and `B3_DECISIONS_WP-02b.tsv` (B3D-WP-02b-01..20, BD-078..089, 540, 651, 652, 750, 840, 865), following MO_B3_DECIDER.md. Where the two files overlap, each point is decided once and the other row says "same as".

Files in this directory:
- `DRAFT_WP-02.tsv`: the 48 decisions.
- `EDITS_WP-02.tsv` (req_id, part, old, new): every plan edit, primary and companion.
- `PATCHES_WP-02.tsv` (id, field, old, new, reason): exact bead text patches and `depends+` edges.
- `ROUTE_WP-02.tsv` (bead, req_id, change): every bead change.

The formats match the WP-01 files. In the decision column, companion edits use «old» → «new».

## Counts by scope

| Lane | answered | bead-only | plan+beads | total |
|---|---|---|---|---|
| WP-02a | 1 | 15 | 12 | 28 |
| WP-02b | 0 | 11 | 9 | 20 |
| all | 1 | 26 | 21 | 48 |

There are 38 plan edits (21 primary, 17 companion), 38 bead patches (3 of them `depends+`) and 103 route rows.

## Lead rulings applied

- **Refusal codes.** B3D-WP-01b-07 already holds 244.
  - LedgerUnwritable is now **245** (exit 5) and DeterminismScanViolation is **246** (exit 8).
  - The ADR-GUARD-02 range edit and the exit-sentence edit are rebased on the post-WP-01 text (`210–244,` → `210–246,`).
  - Both new register lines are inserted before the untouched 490 line, so they never collide with WP-01b-07's 243/244 edit.
- **Philox layers.** B3D-WP-02a-19 stands as the replicate layer (INV-CX-2).
  - A P2 §12.4 companion states the composition: `KernelCtl.seed` is K_n, and an identity-keyed draw XORs K_n's `seed` and `tile` into the B3D-WP-01a-16 tuple key, with r = n and `kernel` from the KernelRow.
  - The XOR keeps WP-01a-16's accepted bytes and BD-041's golden as they are.
  - It also makes sealed draws depend on the secret seed root. Without it, a public identity alone would fix every draw, which would break INV-P1.
- **Verification.** Every `old` was checked against the live plan parts, which already hold all 42 WP-01 edits.
  - Each old occurs exactly once, applied in TSV order and in reverse.
  - Every bead patch `old` occurs exactly once in the live beads.tsv field.
  - The patched dependency graph has no cycle.

## Plan+beads items ranked by beads unblocked

"Beads" counts the distinct bead ids in beads_changed.

| Rank | req_id | Part (primary) | Companions | Beads | Bead ids |
|---|---|---|---|---|---|
| 1 | B3D-WP-02a-03 | P2.md | 3 (P2.md) | 6 | BD-006, BD-040, BD-060, BD-062, BD-078, BD-651 |
| 2 | B3D-WP-02b-11 | P2.md | 2 (P2.md) | 5 | BD-007, BD-078, BD-079, BD-087, BD-088 |
| 3 | B3D-WP-02a-01 | P2.md | 0 | 4 | BD-060, BD-066, BD-068, BD-865 |
| 4 | B3D-WP-02a-02 | P2.md | 0 | 4 | BD-060, BD-065, BD-066, BD-068 |
| 5 | B3D-WP-02b-03 | P4.md | 1 (P5A.md) | 4 | BD-068, BD-081, BD-652, BD-865 |
| 6 | B3D-WP-02a-09 | P4.md | 0 | 3 | BD-041, BD-066, BD-865 |
| 7 | B3D-WP-02a-16 | P5A.md | 0 | 3 | BD-021, BD-071, BD-348 |
| 8 | B3D-WP-02b-02 | P5A.md | 2 (P5A.md) | 3 | BD-083, BD-084, BD-865 |
| 9 | B3D-WP-02b-06 | P4.md | 1 (P4.md) | 3 | BD-006, BD-081, BD-082 |
| 10 | B3D-WP-02b-14 | P6_lead.md | 1 (P2.md) | 3 | BD-007, BD-081, BD-540 |
| 11 | B3D-WP-02a-05 | P2.md | 0 | 2 | BD-060, BD-063 |
| 12 | B3D-WP-02a-06 | P2.md | 0 | 2 | BD-030, BD-062 |
| 13 | B3D-WP-02a-07 | P2.md | 0 | 2 | BD-060, BD-065 |
| 14 | B3D-WP-02b-01 | P4.md | 2 (P4.md) | 2 | BD-081, BD-865 |
| 15 | B3D-WP-02b-13 | P2.md | 2 (P2.md) | 2 | BD-040, BD-088 |
| 16 | B3D-WP-02b-17 | P2.md | 1 (P2.md) | 2 | BD-070, BD-840 |
| 17 | B3D-WP-02a-11 | P2.md | 0 | 1 | BD-066 |
| 18 | B3D-WP-02a-18 | P5A.md | 0 | 1 | BD-077 |
| 19 | B3D-WP-02a-19 | P5A.md | 1 (P2.md) | 1 | BD-073 |
| 20 | B3D-WP-02a-27 | P5A.md | 1 (P5A.md) | 1 | BD-073 |
| 21 | B3D-WP-02b-09 | P4.md | 0 | 1 | BD-086 |

## Overrides of the lane recommendation

- **B3D-WP-02a-01**: The lane recommended u16le enum tags. This row uses u8 tags, per plan:639 and to match B3D-WP-01a-46.
- **B3D-WP-02a-05**: The lane put cites in a separate CAS object. An inline field needs no extra fetch at commit and keeps one record digest.
- **B3D-WP-02a-08**: The lane recommended moving the types to S0. That conflicts with the BD-059 freeze, and §10.6 already gives them a home.
- **B3D-WP-02a-09**: The lane recommended moving Certificate to S0. The plan already places it in S1, and K needs only the S0 CertRef.
- **B3D-WP-02a-11**: Partial override: the lane asked for a new FMT id. The spelling rules are enough without one.
- **B3D-WP-02a-13**: The lane recommended an unsigned token (b). That is rejected, because the agent could forge it.
- **B3D-WP-02a-16**: The lane would arm GATE-SUB-01 and rerun main alone. The kill is a count trigger with its own M2 record, so both are dropped.
- **B3D-WP-02a-19**: The lane recommended (a), BD-041's identity tuple with seed_root bound into it. ReplicatePlan carries no tuple, so this row derives in its own context (the lane's (c)). The lead then ruled that the tuple key is the per-draw layer, composed by XOR.
- **B3D-WP-02a-20**: The lane recommended (a), staging finished outputs in CAS with a BD-073 → BD-061 edge. Cancelled carries no outputs (plan:10139), so this row combines (b), rerun the plan, with (c), a ledger-record checkpoint of the done ids.
- **B3D-WP-02a-21**: The lane recommended a new interface edge. Moving the check to the bead that adds fsqlite needs no edge.
- **B3D-WP-02a-24**: The lane named `xtask ci`. That would recurse.
- **B3D-WP-02b-06**: For (f), 330 replaces the lane's request for a new exit-7 code. It is already the role refusal.
- **B3D-WP-02b-11**: The lane recommended (b), with each run bead committing its own row. That fails GATE-REG-01 from commit 1.
- **B3D-WP-02b-13**: The lane's (a) list is kept, with sin_cos and powi added so that no std transcendental escapes.
- **B3D-WP-02b-19**: The lane recommended (a), resolving the campaign from public receipts that bind sealed certificate digests. No §27.4 type carries a certificate digest (plan:8062–8064), so the campaign is passed explicitly.

## Undecided or open items (for the lead or the owner; not guessed)

- **B3D-WP-02a-13**: Where the remote's public key is pinned (a registry row or the host provisioning record) is for the lead and the owner.
- **B3D-WP-02a-15**: The owner provisions the `fforest-ledger-operator` group.
- **B3D-WP-02a-28**: Owner action: push both commits to named refs, or provide bundles to the lead (see decision).
- **B3D-WP-02b-03**: The Ed25519 crate name and exact pin, and the owner's ratification of OPEN-AUTH-1 for non-Real M0 use.
- **B3D-WP-02b-04**: If no FF-AS-00 lock crate gives peer credentials safely on both targets, the lead adds a §30.6 allowlist row.
- **B3D-WP-02b-05**: The owner runs provisioning on each target host.
- **B3D-WP-02b-11**: Other WPs' gates need claim types too. The lead should confirm them when BD-007 seeds the rows.
- **B3D-WP-02b-16**: The owner picks the backup and journal cipher (OPEN-LEDGER-2 territory, plan:2339).
- **New codes.** 245 and 246 follow the lead's ruling. 629 ReceiptNotReleased is this draft's choice: no other draft claims it, and the lead should confirm it.

## Owner action (B3D-WP-02a-28)

The gate waits on the owner, and no bead produces the bundle. Before BD-077's GATE-SUB-01 run (and BD-446's GATE-LIFT-01), the owner does one of the following for each of FF-SIM-00 `f2cc89fb856c8a187c5ff93f786ab399ffb9fa87` and FF-FA-00 `b91345bc593669140b3b748cac98781b3ece8c92`:
- push the commit to a named branch or tag on its declared remote; or
- create a `git bundle` holding it and hand the file to the lead, who stores it in CAS and records `Bundle{sha256, cas}` in the franken-stack.lock row.

BD-012's check-pins accepts either form, and BD-077 verifies it. Until then GATE-SUB-01 records Fail/529 and BD-077 stays open. "Every FF-* git row" is not narrowed.

## Application order and coupling

- Apply B3D-WP-02a-03 before B3D-WP-02b-13. Both insert a register line before FFOREST-REF-490, and that order keeps 243 < 244 < 245 < 246.
  - Applied in reverse, the edits still succeed but leave 246 above 245.
  - 02a-03's range and exit-sentence companions carry 246 for 02b-13. If the lead drops one code, edit those two companions.
- B3D-WP-02a-19's P5A primary and P2 companion should land together.
- B3D-WP-02b-03's P4 primary and P5A allowlist companion should land together.
- New edges, all inside WP-02:
  - BD-652 depends+ BD-067 (B3D-WP-02a-12)
  - BD-074 depends+ BD-062 (B3D-WP-02a-20)
  - BD-077 depends+ BD-540 (B3D-WP-02a-23)
  - No cross-WP edge is added.

Bead changes outside WP-02 (text only, no edges):
- BD-006 (WP-00): B3D-WP-02a-03, B3D-WP-02b-06
- BD-007 (WP-00): B3D-WP-02b-11, B3D-WP-02b-14
- BD-012 (WP-00): B3D-WP-02a-28
- BD-021 (WP-00): B3D-WP-02a-16
- BD-030 (WP-01): B3D-WP-02a-06
- BD-040 (WP-01): B3D-WP-02a-03, B3D-WP-02b-13
- BD-091 (WP-03): B3D-WP-02a-21
- BD-280 (WP-08): B3D-WP-02a-26
- BD-282 (WP-08): B3D-WP-02b-12
- BD-348 (WP-10): B3D-WP-02a-16
- BD-446 (WP-14): B3D-WP-02a-28

## Relation to other drafts

- **B3D-WP-01a-46.** It uses the same u8 tag, integer and f64 rules as B3D-WP-02a-01, so the §12 rule and FMT-CLAIM-2 agree.
- **B3D-WP-01a-10.** B3D-WP-02a-25 is the same as it. B3D-WP-02a-06 supplies the LedgerCell constructor that it defers to.
- **B3D-WP-01a-16.** It routed BD-073 through the identity tuple. The lead dropped that route, and the two layers now compose as described above.
- **B3D-WP-01a-13.** Its field split applies here:
  - BD-006 seeds the App. I rows for 245, 246 and 629.
  - BD-040 completes 245 and 246.
  - BD-081 completes 629.
- **B3D-WP-01b-07.** It holds 244, which is why this draft renumbers its codes.
