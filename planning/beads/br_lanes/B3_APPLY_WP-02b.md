# B3 apply pass, lane WP-02b

Lane WP-02b folded all of its lead decisions into its 18 beads (B3D-* ids; register `planning/beads/B3_DECISIONS.md`). Routed changes: `python3 -I planning/tools/b3_route.py --lane WP-02b` (50 rows, all applied).

Every bead went through the same steps:

- Each cited `OPEN-B3` line was removed.
- Pinned specifics gained a `LEAD DECISION <req_id>: ...` line, with exact values, for every request the bead cited and every routed request.
- Scope, Interfaces, Tests and the "Added by B3" acceptance items were updated, with a test for each decided refusal code.
- The "Plan done_when (verbatim)" paragraph was re-synced to br's current done_when, and the acceptance prefix was left equal to it.
- Each bead was applied with `br update <id> --description-file ... --acceptance-criteria ... --add-label b3 --remove-label open-b3 --no-auto-import --no-auto-flush --json`.

Checks:

- `tools/verify_apply.py` (scratch) confirms that for every bead: no `OPEN-B3` is left; a LEAD DECISION line exists for each cited and routed id; br's description equals the file; the acceptance prefix equals the lead's done_when and is contained in the description; and the labels hold `b3` but not `open-b3`.
- `br sync --flush-only --json` succeeded.
- `br_check.py --phase B3` (`$BUILD_SSD/tmp/brconv/b3/WP-02b/check_apply.md`) lists no row naming any of these beads. Its 546 structure rows all belong to other lanes' beads.

No dependency was added: the two routed edges (BD-652 → BD-067, BD-077 → BD-540) were already present.

## Per bead

| Bead | br id | OPEN-B3 folded (B3D-WP-) | Route rows applied | OPEN-B3 left | Label state | Edges | Bytes |
|---|---|---|---|---|---|---|---|
| BD-078 | ff-bd-078-7p2 | 02b-11 | 5: 02a-03, 02b-11, 02b-15, 02b-16, LEAD-02 | 0 | `open-b3` removed; `b3` kept | none needed | 16075 |
| BD-079 | ff-bd-079-bk7 | 02b-11, 02b-12 | 2: 02b-11, 02b-12 | 0 | `open-b3` removed; `b3` kept | none needed | 13499 |
| BD-080 | ff-bd-080-1vf | 02b-04, 02b-05 | 1: 02b-05 | 0 | `open-b3` removed; `b3` kept | none needed | 15812 |
| BD-081 | ff-bd-081-q8w | 02b-01, 02b-02, 02b-03, 02b-04, 02b-06 | 6: 02b-01, 02b-03, 02b-04, 02b-06 (2 rows), 02b-14 | 0 | `open-b3` removed; `b3` kept | none needed | 26478 |
| BD-082 | ff-bd-082-qql | 02b-06, 02b-19 | 2: 02b-06, 02b-19 | 0 | `open-b3` removed; `b3` kept | none needed | 15345 |
| BD-083 | ff-bd-083-ktf | 02b-02, 02b-04, 02b-05, 02b-07 | 3: 01b-12, 02b-02, 02b-07 | 0 | `open-b3` removed; `b3` kept | none (BD-052 consumes at run time; an edge would be a cycle, per 01b-12) | 13256 |
| BD-084 | ff-bd-084-6p6 | 02b-01, 02b-02 | 1: 02b-02 | 0 | `open-b3` removed; `b3` kept | none needed | 10879 |
| BD-085 | ff-bd-085-7gn | 02b-04, 02b-08 | 1: 02b-08 | 0 | `open-b3` removed; `b3` kept | none needed | 9794 |
| BD-086 | ff-bd-086-fpx | 02b-05, 02b-09 | 3: 02b-05, 02b-08, 02b-09 | 0 | `open-b3` removed; `b3` kept | none needed | 13917 |
| BD-087 | ff-bd-087-b4q | 02b-05, 02b-10, 02b-11 | 2: 02b-10, 02b-11 | 0 | `open-b3` removed; `b3` kept | none (no BD-735 edge, per 02b-10) | 12593 |
| BD-088 | ff-bd-088-j7w | 02b-11, 02b-13 | 2: 02b-11, 02b-13 | 0 | `open-b3` removed; `b3` kept | none needed | 13697 |
| BD-089 | ff-bd-089-y90 | 02b-20 | 1: 02b-20 | 0 | `open-b3` removed; `b3` kept | none needed | 11622 |
| BD-540 | ff-bd-540-3im5 | 02b-14 | 2: 02a-23, 02b-14 | 0 | `open-b3` removed; `b3` kept | BD-077 → BD-540 checked present (the lead's edge; BD-077 is WP-02a's) | 14710 |
| BD-651 | ff-bd-651-ty7l | 02b-15 | 3: 02a-03, 02b-15, LEAD-02 | 0 | `open-b3` removed; `b3` kept | none needed | 15447 |
| BD-652 | ff-bd-652-7ehv | 02b-03, 02b-16 | 4: 02a-12 (2 rows, one `depends+ BD-067`), 02b-03, 02b-16 | 0 | `open-b3` removed; `b3` kept | BD-652 → BD-067 checked present; not re-added | 18481 |
| BD-750 | ff-bd-750-hghx | 02b-18 | 2: 02a-22, 02b-18 | 0 | `open-b3` removed; `b3` kept | none needed | 13314 |
| BD-840 | ff-bd-840-u40t | 02b-12, 02b-17 | 4: 02a-13, 02b-12, 02b-17, LEAD-02 | 0 | `open-b3` removed; `b3` kept | none needed (title already patched by the lead) | 15915 |
| BD-865 | ff-bd-865-9jxn | 02b-01, 02b-02, 02b-03 | 6: 02a-01, 02a-09, 02b-01, 02b-02, 02b-03, LEAD-02 | 0 | `open-b3` removed; `b3` kept | none needed | 25158 |

Route-row ids are B3D-WP-* except LEAD-02 (B3D-LEAD-02). Total: 50 rows over 18 beads.

## Follow-up pass: LEAD-05 and LEAD-07

The 6 LEAD-07 rows from `b3_route.py --lane WP-02b` are all applied: BD-080 02b-21, BD-083 02b-22, BD-081 02b-23, BD-082 02b-23, BD-840 02b-25, BD-079 02b-25. The LEAD-05 confirmations are also folded into BD-865, BD-081, BD-085, BD-086 and BD-652. Each decision has a `LEAD DECISION <id>` line in Pinned specifics; 02b-25 is answered by the plan, which is cited in Provenance.

- The decided tests were added: the 330 cases, 218 at sealer start, and 225 when the outcome claims are absent.
- No dependency was added. 02b-21 rules out a BD-072 edge, and BD-083 already reaches BD-080 through BD-081.
- No OPEN-B3 line or `open-b3` label was reintroduced.

Checks after the pass:

- `tools/verify_apply.py` reports 0 problems over all 18 beads, against the 50 earlier rows plus the 6 new ones (`routes_all.txt`).
- `br sync --flush-only --json` succeeded.
- `br_check.py --phase B3` names none of these beads. Its 507 rows (2 fidelity, BD-030 and BD-058; 505 structure) belong to other lanes.

| Bead | Decision | Bytes now |
|---|---|---|
| BD-079 | 02b-25 (answered) | 13499 |
| BD-080 | 02b-21 | 15812 |
| BD-081 | 02b-23, LEAD-05 | 26478 |
| BD-082 | 02b-23 | 15345 |
| BD-083 | 02b-22 | 13256 |
| BD-085 | LEAD-05 | 9794 |
| BD-086 | LEAD-05 | 13917 |
| BD-652 | LEAD-05 | 18481 |
| BD-840 | 02b-25 (answered) | 15915 |
| BD-865 | LEAD-05 | 25158 |

### Resolved by the lead

1. **B3D-LEAD-05, BD-865, BD-081.** §27.7 now states the P-8 JSON of the S0 `Refusal` payload, and the §27.4 `Finalized` comment uses `derive_key("FMT-RECEIPT-1/core")`. The beads' mismatch notes are removed, and BD-865 quotes the edited §27.7 sentence.
2. **B3D-LEAD-05, BD-865, BD-081.** The `SealerAttestation` signs the Receipt's §12 bytes minus `sealer.sig`. Added tests: BD-865 `attestation_signs_receipt_minus_sig`, BD-081 F24.
3. **B3D-LEAD-05, BD-652.** Recovery signatures sign context ‖ NUL ‖ the P-8 v1 bytes.
4. **B3D-LEAD-05, BD-081.** `retry_after_s` rounds up to whole seconds (added test F28).
5. **B3D-LEAD-05, BD-085, BD-086.** Canary checks are digest-only, over 64-hex windows.
6. **B3D-LEAD-05, BD-086.** A non-relative fixture path and an unknown predicate id refuse 218 (tests `non_relative_fixture_218`, `unknown_predicate_218`).
7. **B3D-WP-02b-21, BD-080.** The `sealer::peer::{own_uid() -> u32, peer_uid(&UnixStream) -> Result<u32, Refusal>}` helper works over libc `getuid` and `getpeereid` / `SO_PEERCRED`. A peer that is neither the sealer's own uid nor an authorized principal refuses 330. There is no runtime API and no BD-072 edge. Tests: `unknown_peer_330` and three helper tests.
8. **B3D-WP-02b-22, BD-083.** The client-side P3 calls `peer_uid` on its connected socket and refuses 330 unless the server uid equals `sealer_uid`. Tests: `client::server_uid_mismatch_330`, `client::server_uid_match_proceeds`.
9. **B3D-WP-02b-23, BD-081, BD-082.** `config/sealer_principals.toml` (`sealer_uid`, `[[principal]] name, uid`) is read at start. A missing or unparsable file refuses 218, and the sealer does not start (BD-081 F25; BD-082 `open_without_principals_218`). A uid without a principal row gets 330 (F26). Each campaign record carries `derive_key("FFOREST-SEALER-PRINCIPALS-1")` over the P-8 bytes (F27; `open_records_principals_digest`).
10. **B3D-WP-02b-25 (answered), BD-840, BD-079.** `earliest_available_lo` is the minimum `TemporalStamp.available.lo` over the resolving outcome claims; with no resolving outcome claim the result is 225, fail closed. Plan lines cited in Provenance: plan_now 1140–1146 (`TemporalStamp`) and 2407 (GATE-ANCHOR-01). Tests: `bundle::no_resolving_outcome_claim_225`, `bundle::earliest_lo_is_min_over_resolving_claims`, `gate_anchor_01::no_outcome_claims_225`, `gate_anchor_01::earliest_lo_is_minimum`.

## Open items flagged for the lead

No decision was left unapplied. Each item below is a gap the decision text leaves; the bead records the B3 reading in a "Flag for the lead" consideration.

1. **BD-080, BD-083.** B3D-WP-02b-21 raises two questions. (a) Direct libc calls (`getuid`, `getpeereid`, `getsockopt(SO_PEERCRED)`) need `unsafe` blocks in forestry code, while §30.6 P-11 keeps `#![forbid(unsafe_code)]` on forestry crates. Is a safe-wrapper dependency (with an allowlist row) or a named exception intended? (b) The helper is called "private" to fforest-sealer, but BD-083's client check in the `fforest-gym` library (`arena::probe`) must call the same `peer_uid`, and a library cannot call a bin-private item. Where does `sealer::peer` live, and at what visibility?
2. **BD-081.** B3D-WP-02b-23 does not say whether `sealer_uid` must equal `own_uid()` at start. No such check was added.
3. **BD-082.** Still open: the arguments of `fforest-sealer campaign open|close` (`open <contract>` / `close <CampaignId>`) and its refusal under a wrong uid (330) are B3 readings. New reading: the "campaign record" that carries the principals digest is taken to be the sealer-private CELL-GYM campaign record, not the `Opened` transcript entry, whose fields BD-865 froze.
4. **BD-086.** Still open: no code is named for a check-seal run made under the wrong account; the bead makes it an unscored, non-zero run. The closed predicate-id names are B3 names.
5. **BD-652.** Still open: the fixture cipher's construction, and restore behaviour on a wrong fixture key (241, writes closed), are B3 readings.
6. **BD-078, BD-079, BD-087, BD-088.** Where the plan gives no wording, the run beads carry a B3 proposal for the scope string. Each run bead freezes it before its first run (B3D-WP-02b-11).
7. **BD-079, BD-840.** For consistency with B3D-WP-02b-24 (routed to BD-068 and BD-330, not to this lane), the beads now say that GitReceive signatures are checked only against `registries/witness_keys.toml` rows. BD-840 no longer mentions keys carried in the bundle. No route row asked for this; it is mirrored text only.
8. **BD-540.** The BD-626 → BD-540 producer question has no register entry and is left as is.
9. **(none).** The Philox draw-key ruling touches none of this lane's beads.

## Files

- Applied descriptions: `$BUILD_SSD/tmp/brconv/b3/WP-02b/BD-*.md`. Log: `apply2_log.jsonl`.
- Scripts: `tools/apply2.py` (apply), `tools/verify_apply.py` (verification), `tools/stalequote.py` (finds quotes that are stale against the edited plan; none remain).
- Snapshots before this pass: `now__<br id>.json`.
