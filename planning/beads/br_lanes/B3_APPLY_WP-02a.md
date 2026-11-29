# B3 apply pass: lane WP-02a (BD-060 to BD-077)

Run on 2026-11-29, following `MO_B3_APPLY.md` with <LANE> = WP-02a. The pass ran in three rounds:
1. the first apply, covering the 52 rows that `python3 -I planning/tools/b3_route.py --lane WP-02a` routed;
2. batch LEAD-04: B3D-WP-02a-29, plus the lead's confirmation of the apply-pass readings;
3. batch LEAD-07: B3D-WP-02b-24.

**Inputs**
- `planning/beads/B3_DECISIONS.md`: the entries for every routed id and every id the beads cited.
  - All 29 B3D-WP-02a requests are decided.
  - Also read: WP-01a-10, 15, 17 and 47; WP-02b-03, 04, 12, 17, 18, 19 and 24; LEAD-02.
- The assembled current plan, `plan_now.md`, sha256 `1a6176615e5f6e4775c50a65484c05c6e9bacd408830756f8a2747aa73bdd5b5`.

**Method**
- Each bead started from br's current description, which already held the lead's patched done_when line.
- For every decided request a bead cited, I removed its `OPEN-B3` line and added a `LEAD DECISION <id>:` bullet with exact content to Pinned specifics. Scope, Interfaces, Tests and the "Added by B3" acceptance items were then rewritten to match.
- Every decided refusal code has a named test, and every decided hook has a signature and a named implementer.
- Provenance keeps the `plan_final.md` sha256 and adds a line for each round, carrying the `plan_now.md` sha256.
- The acceptance in br is the `beads.tsv` done_when verbatim, followed by the "Added by B3" items.
- br was updated with argument lists only, using `--no-auto-import --no-auto-flush`.

## Per bead

All 54 route rows are applied: 52 in the first round, plus 02a-29 and 02b-24. No OPEN-B3 lines remain on any bead, and `open-b3` is off all 18.

| Bead | br id | Requests folded (LEAD DECISION lines) | Route rows applied | OPEN-B3 left | Label `open-b3` | Bytes |
|---|---|---|---|---|---|---|
| BD-060 | ff-bd-060-9xc | 02a-01, 02, 03, 04, 05, 07 | 6/6 | none | removed | 28,035 |
| BD-061 | ff-bd-061-1ld | 01a-47 | 1/1 | none | was absent | 16,239 |
| BD-062 | ff-bd-062-6a7 | 02a-01, 03, 06 | 2/2 | none | removed | 23,662 |
| BD-063 | ff-bd-063-vew | 02a-05 | 1/1 | none | removed | 11,715 |
| BD-064 | ff-bd-064-r6a | 01a-10; 02a-25 (answered, plan:2167, plan:2170) | 1/1 | none | removed | 13,667 |
| BD-065 | ff-bd-065-8nj | 02a-02, 07, 08, 26; LEAD-02 | 5/5 | none | removed | 20,662 |
| BD-066 | ff-bd-066-wu9 | 01a-15; 02a-01, 02, 09, 10, 11; readings confirmed (02a-29) | 6/6 | none | removed | 21,473 |
| BD-067 | ff-bd-067-p2d | 02a-10, 12; 02b-19 | 3/3 | none | removed | 17,055 |
| BD-068 | ff-bd-068-nlq | 02a-01, 02, 13; 02b-03, 02b-12, 02b-24; reading confirmed (02a-29) | 6/6 | none | removed | 22,864 |
| BD-069 | ff-bd-069-kv2 | 02a-01, 14 | 1/1 | none | removed | 10,040 |
| BD-070 | ff-bd-070-gzi | 02a-15; 02b-17, 02b-19; readings confirmed (02a-29) | 3/3 | none | removed | 16,879 |
| BD-071 | ff-bd-071-64f | 02a-16; reading confirmed (02a-29) | 1/1 | none | removed | 14,928 |
| BD-072 | ff-bd-072-1bg | 02a-17, 18; 02b-04 | 2/2 | none | removed | 15,717 |
| BD-073 | ff-bd-073-k4r | 01a-15, 01a-17; 02a-19 (keyed-hash override), 20, 27, 29 | 6/6 | none | removed | 23,444 |
| BD-074 | ff-bd-074-xk3 | 02a-20; readings confirmed (02a-29) | 2/2 (the lead's edge to BD-062 was already present) | none | removed | 13,472 |
| BD-075 | ff-bd-075-fqx | none routed; the plan fixture now sets `ReplicatePlan.now`/`class` (02a-27) | 0/0 | none | was absent | 8,669 |
| BD-076 | ff-bd-076-eej | 02a-21; LEAD-02 | 2/2 | none | removed | 11,075 |
| BD-077 | ff-bd-077-uuv | 02a-17, 18, 22, 23, 24, 28; 02b-18 | 6/6 (the edge to BD-540 was already present) | none | removed | 21,602 |

**Edges.** None were added in any round. The two `depends+` rows were already in br:
- BD-074 → BD-062 (02a-20), added by the lead;
- BD-077 → BD-540 (02a-23), added by B3.

## LEAD-04: B3D-WP-02a-29 (BD-073)

I raised this request in the first round. The lead ruled:
- The draw-key composition is S0 `fforest-core::kernelctl::draw_key(replicate: &PhiloxKey, identity: &PhiloxKey) -> PhiloxKey`, built by BD-041 together with its golden and the different-replicates property.
- BD-073 keeps the K_n derivation and passes K_n to kernels as `KernelCtl.seed`.

Changes to BD-073:
- **Removed:** its own `draw_key`, the composed-key golden, the tests `draw_key_golden`, `draw_key_differs_across_replicates` and `draw_key_not_xor`, the `FFOREST-PHILOX-1/draw` entry in CONTRACT.md, and e2e step 7's draw-key print.
- **Added:** Scope item 3a now states the S0 function's derivation for reference, with BD-041 as its owner and kernels as its only callers. A new test, `replicates::ctl_seed_is_k_n`, and a new acceptance item, "`fforest-runtime` contains no draw-key composition function".

The lead also confirmed the first-round readings. Each affected bead now records the confirmation in place of its earlier hedge:
- BD-070: the replay row lists 110, 217, 218, 219 and 243, and all seven schema ids take the `ledger.` prefix.
- BD-073: seed_root is its 16-byte PhiloxKey with no version prefix.
- BD-066: the trace list keeps the u16le version, and decoding a ThreadVariant certificate refuses 218.
- BD-068: the token's signed bytes keep the u16le version.
- BD-071: the statistic sums each closure's start-to-end time.
- BD-074: the checkpoint test uses a scratch ledger, with `fforest-ledger` only as a dev-dependency of `fforest-runtime` (no production S1 → S1 edge).

## LEAD-07: B3D-WP-02b-24 (BD-068)

This is the witness-key registry, `registries/witness_keys.toml`. Each row is `{ remote: String, ed25519_pub: hex32, key_id: hex32 = SHA-256 of the key, added_by: Principal }`.

What BD-068 now says:
- **Lookup:** a token is verified only against the registry row for its remote.
- **Refusals:** an unknown remote or key refuses 218 on decode and verify, and 225 in `gate_eligible`.
- **Freeze and keys:** the registry digest is bound in the M0 freeze (BD-330). The owner supplies the real key; fixtures use synthetic keys only.
- **Types and signatures:** Interfaces define `WitnessKeyRow`, `WitnessKeys::load` and `WitnessKeys::lookup`. `verify` and `verify_offline` now take the remote name and the loaded registry.
- **Tests added:**
  - `witness::unknown_remote_218`
  - `witness::unknown_key_gate_225`
  - `witness_keys::load_rows`
  - `witness_keys::key_id_mismatch_218`
  - `witness_keys::no_tofu`

I added no OPEN-B3 line, and I lifted `open-b3`.

Two details apply the decision; neither changes it:
1. **The remote comes from the cell, not the token.** The token's signed bytes hold a key id but no remote field. The verifier is therefore told which remote the cell witnesses to, and looks up that remote's row.
2. **A malformed row fails at load.** A registry row whose `key_id` is not SHA-256 of its `ed25519_pub` is rejected when the registry loads (218), and an inline table refuses 527 under the §30.6 TOML subset.

## First-round notes that still stand

- **BD-073's description was stale in br.** Its done_when line lacked the B3D-WP-02a-27 sentence. It now equals `beads.tsv`. The acceptance was already correct.
- **BD-077 waits on an owner action (B3D-WP-02a-28).** The owner must push FF-SIM-00 and FF-FA-00 to named refs or hand over git bundles. This is an owner action, not an open request, so `open-b3` is off. Until it is done, GATE-SUB-01 records Fail/529 and the bead stays open.
- **BD-070 fields the decision does not list.** These keep the bead's values under §29.4's rules:
  - `pagination_supported = false`;
  - `batch_stdin_supported = false`;
  - `dry_run = "n/a"`;
  - `confirm_digest_required = false`;
  - MCP included for every read row.
- **Details BD-060 to BD-065 leave to CONTRACT.md:**
  - which digest names an orphan file (BD-062);
  - how genesis checks "expected absence": no `head` file under `writer.lock`;
  - the M0 admitted filesystems for 245, taken from BD-651's done_when (ext4 on x86_64-linux, APFS on aarch64-darwin);
  - the v1 FMT-FCST-1 decoder that produces `LegacyAuthorSegment`, assigned to BD-277.
- **BD-076 no longer names BD-091 in its body** (LEAD-02). The ownership note sits in Provenance only.

## Checks (after LEAD-07)

- **Validator.** `apply/validate2.py` passed all 18 beads with 0 errors. It checks:
  - headings and size;
  - no pointer phrases;
  - the done_when prefix;
  - no OPEN-B3 line for a decided id;
  - a LEAD DECISION line for every required id, now including 02a-29 on BD-073 and 02b-24 on BD-068;
  - both sha256 values in Provenance.
- **Verification.** `apply/verify2.py` re-read br. For all 18 beads, the description and acceptance are byte-equal to the scratch files, no bead has `open-b3`, and edges and titles are unchanged. `.beads/issues.jsonl` holds the updated text for the six beads changed in rounds 2 and 3.
- **Sync.** `br sync --flush-only --json` reported 0 errors.
- **br_check.** `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-02a/check_apply.md` reported problems=546, all structure, with no graph or cycle problems, and no listed row names a WP-02a bead. br_check lists at most 400 notes, so I re-ran its per-issue rules on the 18 lane beads (`apply/check_mine.py`): 0 problems.
- **Routing.** `b3_route.py --lane WP-02a` shows exactly the two rows folded in rounds 2 and 3: 02a-29 on BD-073 and 02b-24 on BD-068.

Scratch files are in `$BUILD_SSD/tmp/brconv/b3/WP-02a/apply/`:
- `<pid>.new.md`: the descriptions as applied;
- `<pid>.acceptance.txt`;
- `show_*.json`: br state before the pass;
- the edit scripts `ed0NN.py`, `ed_lead04.py` and `ed068_lead07.py`;
- `validate2.py`, `apply2.py`, `verify2.py`, `check_mine.py` and `verify2.json`.

**Sub-agents.** In the first round I used one forked agent, for BD-060 to BD-065. The harness refused a second spawn (concurrent-agent limit), so I did BD-066 to BD-077 myself. Rounds 2 and 3 used no sub-agents, as the lead asked.
