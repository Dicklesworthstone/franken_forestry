# B3 lane WP-02a report

- **Lane:** WP-02a, the first half of WP-02 (ledger, CAS, certificates, replay, witness, runtime admission).
- **Beads:** 18, BD-060 through BD-077.
- **Plan:** `planning/snapshots/plan_final.md`, sha256 80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523 (verified).
- **Scratch:** `$BUILD_SSD/tmp/brconv/b3/WP-02a/`. It holds descriptions, acceptance files, `apply.py`, `validate.py`, `verify_applied.py` and `check.md`.
- **Decision requests:** `planning/beads/br_lanes/B3_DECISIONS_WP-02a.tsv`, 28 rows (B3D-WP-02a-01 to -28). `b3_decisions.py` reports bad_rows=0.

Every bead got the nine-heading description through `--description-file`. Its acceptance is the plan done_when verbatim followed by "Added by B3" items, passed as an argument list with no shell interpolation. Each bead got label `b3`, plus `open-b3` where it cites an OPEN-B3 request.

After applying, `verify_applied.py` confirmed for every bead:
- the stored description and acceptance are byte-identical to the scratch files;
- the labels are correct;
- every prior dependency is kept.

No bead was split, deleted, closed or tombstoned.

## Beads

The "Tests named" column counts the named unit and property tests, followed by the e2e script.

| br id | plan id | description bytes | tests named | edges added | splits | OPEN-B3 ids |
|---|---|---|---|---|---|---|
| ff-bd-060-9xc | BD-060 | 18027 | 25; e2e/ledger_codec.sh; fuzz/ledger_decode | — | — | 01, 02, 03, 04, 05 |
| ff-bd-061-1ld | BD-061 | 14014 | 21; e2e/cas.sh | — | — | — |
| ff-bd-062-6a7 | BD-062 | 13771 | 17; e2e/ledger_fence.sh | — | — | 01, 03, 06 |
| ff-bd-063-vew | BD-063 | 9479 | 9; e2e/ledger_guard.sh | BD-063 → BD-064 | — | 05 |
| ff-bd-064-r6a | BD-064 | 10842 | 14; e2e/ledger_anchor.sh | — (gains dependents 063, 065) | — | 25 |
| ff-bd-065-8nj | BD-065 | 13470 | 17; e2e/ledger_principal.sh | BD-065 → BD-064 | — | 02, 07, 08, 26 |
| ff-bd-066-wu9 | BD-066 | 15770 | 17; e2e/cert.sh | — | — | 01, 02, 09, 10, 11 |
| ff-bd-067-p2d | BD-067 | 11978 | 12; e2e/replay.sh | — | — | 10, 12 |
| ff-bd-068-nlq | BD-068 | 11537 | 13; e2e/witness.sh | — | — | 01, 02, 13 |
| ff-bd-069-kv2 | BD-069 | 8691 | 9; e2e/ledger_worlds.sh | — | — | 01, 14 |
| ff-bd-070-gzi | BD-070 | 11559 | 13; e2e/ledger.sh | — | — | 15 |
| ff-bd-071-64f | BD-071 | 12069 | 11; e2e/kill_closures.sh | BD-071 → BD-119 (WP-03 exit) | — | 16 |
| ff-bd-072-1bg | BD-072 | 11071 | 10; e2e/runtime_graph.sh | — | — | 17, 18 |
| ff-bd-073-k4r | BD-073 | 13264 | 15; e2e/replicates.sh | — | — | 19, 20, 27 |
| ff-bd-074-xk3 | BD-074 | 9755 | 7; e2e/labruntime.sh | — | — | 20 |
| ff-bd-075-fqx | BD-075 | 8221 | 4 + bench spawn_cost; e2e/fixed_order.sh | — | — | — |
| ff-bd-076-eej | BD-076 | 9566 | 8; e2e/conformance.sh | — | — | 21 |
| ff-bd-077-uuv | BD-077 | 13551 | 9; e2e/gate_sub01.sh | BD-077 → BD-540 | — | 17, 18, 22, 23, 24, 28 |

The e2e scripts follow these conventions:
- Each writes NDJSON with `ts`, `bead`, `step`, `input_sha256`, `expected`, `observed`, `verdict` and `exit_code`. Where the plan pins extra fields (`e2e/cas.sh` `op,root,status,code,exit`), the script adds them.
- Each exits 0 when all steps pass, 8 on failure and 2 on usage error.
- Each bead states the command that runs its script.
- At M0 every script drives a library example, because CLI dispatch is generated at M1 by BD-302.

## Edges added

Each reason below is also recorded in the bead's Considerations.

- **BD-063 → BD-064.** "Unresolvable at its anchor" needs BD-064's construction and validation of FMT-ANCHOR-1 anchors from committed heads.
- **BD-065 → BD-064.** The execution-principal index is an INV-LEDGER-3 projection, built on BD-064's rebuild-at-anchor framework.
- **BD-077 → BD-540.** "FF-AS-00 admission cites the ledger record" needs the gate export imported into the ledger, and BD-540 is the only intake bead.
- **BD-071 → BD-119.** The M2 G-XCHG re-check needs WP-03's mirror-role promote (BD-117) and the terms and authority checks (251/253/264). The edge goes to the WP-03 exit, which is an allowed cross-WP target.

No plan edge was removed. Every bead in the lane still has dependents, so the "no dependents" rule does not apply.

## Handoffs

- **Lead, B3D-WP-02a-01:** one §12 binary byte rule for FMT-LEDGER-1, FMT-CERT-1 and FMT-WITNESS-1 (layout, version marker, Frame.len for the CRC, genesis values).
- **Lead, B3D-WP-02a-02:** BLAKE3 derive-key contexts for the ledger record/head/HumanActId, CertRef, WitnessDigest and FMT-FORECASTER-1, and the composition of SemanticsDigest, BuildDigest and SeedPlanId.
- **Lead, B3D-WP-02a-03:** cell on-disk layout, head and temp-head names, protected-parent permissions, orphan-tail mechanics, batch identity lookup, and detection of non-admitted mounts.
- **Lead, B3D-WP-02a-04:** what "reads N and N−1" means at M0, when only v1 exists.
- **Lead, B3D-WP-02a-05:** how G-LEDGER and GC learn the ids a commit cites, and which anchors count as retained at M0.
- **WP-01 (BD-030), B3D-WP-02a-06:** `LedgerCell(pub u16)` has a public field, which contradicts "an unlisted number never constructs". Also names the refusal for unlisted cells.
- **Lead, B3D-WP-02a-07:** where the author Principal is stored (LedgerRecord has no field) and which kinds require one at M0.
- **WP-08 (BD-277, BD-280) and lead, B3D-WP-02a-08:** SegmentKey, ForecasterIdentity and CorrectionTag are homed in K4 `fforest-verify::forecast`, which WP-08 builds after the WP-02 exit. Recommendation: re-home them in S0.
- **WP-01 (BD-041) and WP-02b (BD-865), B3D-WP-02a-09:** DeterminismClass ownership, and an S0 home for Certificate, KernelRef and KernelRow so that K1 and K4 can consume them.
- **Lead, B3D-WP-02a-10:** the meaning of the FMT-CERT-1 `trace` field, and how replay names the first diverging kernel.
- **Lead, B3D-WP-02a-11:** `registries/kernels.toml` format (FMT id, spelling, sort order, uniqueness).
- **WP-02b (BD-652), B3D-WP-02a-12:** owner of the retention index and tombstone journal behind 243, and the edge direction between BD-067 and BD-652.
- **Lead / OPEN-AUTH-10 owner, B3D-WP-02a-13:** `manifest` of a plain ledger-head witness, and the GitReceive token bytes and verification, given that the signature primitive is M2.
- **WP-01 (BD-040), B3D-WP-02a-14:** the refusal code for a world-merge into Real. Recommendation: 308, exit 7.
- **WP-09 (BD-300, BD-302) and lead, B3D-WP-02a-15:** unpinned values in the ledger verb rows: anchor role, schema ids, report types, bundle format, worlds, latency, kind, refusal lists and id_discovery for digests.
- **Lead, B3D-WP-02a-16:** KILL-SUB-CLOSURES details: pair storage and format, the timing field, the all-closure and main runs, the arming gate record, whether pairs need distinct revisions, and which closures must exist.
- **Lead, B3D-WP-02a-17:** the forbidden asupersync feature set and the "pinned §30.6 graph", and how closures absent at M0 are enumerated.
- **Lead, B3D-WP-02a-18:** the §30.6 table says FF-AS-00 is admitted in "M0 WP-00", while §6 and BD-089 say WP-02.
- **WP-01 (BD-041), B3D-WP-02a-19:** the per-replicate PhiloxKey derivation from `seed_root` and ReplicateId.
- **Lead, B3D-WP-02a-20:** the checkpoint store for cancel and restart (CAS pins, ledger, or done-list only).
- **WP-03 (BD-091), B3D-WP-02a-21:** BD-076's fsqlite::blocking query needs BD-091, which is neither an exit nor an interface bead. The ask is to name BD-091 an interface bead.
- **WP-11 (BD-542, fsci admission at M2) and lead, B3D-WP-02a-22:** the ±fsci P-8 leg has no fsci configuration at M0.
- **WP-02b (BD-540), B3D-WP-02a-23:** widen BD-540 to import WP-02's own gate records, since BD-077 now depends on it.
- **Lead, B3D-WP-02a-24:** the GATE-SUB-01 registered argv. Recommendation: `xtask ci`.
- **WP-01 (BD-037), B3D-WP-02a-25:** reword "(FMT-ANCHOR-1 itself is WP-02)". The codec is BD-030's, and construction from heads is BD-064's.
- **WP-08 (BD-277, BD-280), B3D-WP-02a-26:** whether `SegmentKey.procedure` is the FMT-FORECASTER-1 digest, and how v1 author-segment records are kept out of pooled evidence at M0 (recommendation: 229).
- **Lead, B3D-WP-02a-27:** sources of `KernelCtl.now` and `KernelCtl.determinism` in `run_replicates`, and the pre-spawn validation conditions and refusal code.
- **Owner / lead, B3D-WP-02a-28:** FF-SIM-00 and FF-FA-00 are local-only P-10 Unverified commits, and no bead makes them retrievable, so GATE-SUB-01 cannot pass at M0 as written.
- **WP-02b (BD-082), no request:** BD-067 defines the sealed-certificate dispatch seam in `fforest-ledger::replay` (step 7). BD-082 owns the sealer side and appends its sealed steps to `e2e/replay.sh`.
- **WP-14 (BD-454), no request:** BD-075's spawn/join benchmark JSON is the "own benchmark" evidence for the UA-ASUP-3 row.

## br_check result

The checks were run as follows:
- `br sync --flush-only --json`: success. It exported 639 issues and 2618 dependencies, with errors [].
- `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-02a/check.md`:
  - Workspace-wide: `problems=962 (structure 962); issues=639 tasks=618 plan_beads=618 phase=B3`.
  - Lane beads: **0 problems** on any WP-02a bead (ff-bd-060-9xc through ff-bd-077-uuv). Every reported problem belongs to beads in other lanes that are not yet elaborated.
