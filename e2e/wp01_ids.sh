#!/usr/bin/env bash
# BD-030 e2e: §12.4 core ids, FMT-IDS-1, FMT-ANCHOR-1, sha256, WorldKind, Label, LicenceSet, L-01.
# Writes NDJSON to `${E2E_LOG:-target/e2e/wp01_ids.ndjson}` with ts, bead, step, input_sha256,
# expected, observed, verdict, exit_code. Exits 0 iff every step passes.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-$ROOT/target/e2e/wp01_ids.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

BIN="${IDS_PROBE_BIN:-}"
if [ -z "$BIN" ]; then
  CARGO_PROFILE_DEV_DEBUG=line-tables-only cargo build -q -j 1 -p fforest-core --example ids_probe --locked
  BIN="$ROOT/target/debug/examples/ids_probe"
fi

FAIL=0

run_step() {
  local step="$1" want_rc="$2" needle="$3" expected="$4"
  local in_sha out rc verdict ts line
  in_sha="$(printf '%s' "$step" | shasum -a 256 | awk '{print $1}')"
  set +e
  out="$(printf '%s' "$step" | "$BIN" 2>&1)"
  rc=$?
  set -e
  if [ "$rc" -eq "$want_rc" ] && printf '%s' "$out" | grep -qF "$needle"; then
    verdict="pass"
  else
    verdict="fail"
    FAIL=1
  fi
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  line="$(python3 -c 'import json,sys; print(json.dumps({"ts":sys.argv[1],"bead":"BD-030","step":sys.argv[2],"input_sha256":sys.argv[3],"expected":sys.argv[4],"observed":sys.argv[5],"verdict":sys.argv[6],"exit_code":int(sys.argv[7])}, separators=(",",":")))' "$ts" "$step" "$in_sha" "$expected" "$out" "$verdict" "$rc")"
  printf '%s\n' "$line" | tee -a "$LOG"
}

run_step "parse_each_kind" 0 "parsed=22" "exit 0, all 22 prefixed id kinds parsed"
run_step "wrong_kind" 2 "FFOREST-REF-110" "exit 2, FFOREST-REF-110 on wrong kind"
run_step "short_digest" 2 "FFOREST-REF-110" "exit 2, FFOREST-REF-110 on 11-digit digest"
run_step "ambiguous_digest" 2 "FFOREST-REF-110" "exit 2, FFOREST-REF-110 on ambiguous 12-digit prefix"
run_step "ids_toml_dup_prefix" 8 "FFOREST-REF-218" "exit 8, FFOREST-REF-218 on duplicate prefix"
run_step "ids_toml_explain_without_prefix" 8 "FFOREST-REF-218" "exit 8, FFOREST-REF-218 on explain without prefix"
run_step "anchor_golden_empty" 0 "empty=00000000" "exit 0, empty FMT-ANCHOR-1 is 00000000"
run_step "anchor_golden_sorted" 0 "len=130" "exit 0, 3-row sorted FMT-ANCHOR-1 is 130 bytes"
run_step "anchor_reject_order" 8 "FFOREST-REF-218" "exit 8, FFOREST-REF-218 on unsorted anchor"
run_step "anchor_reject_duplicate" 8 "FFOREST-REF-218" "exit 8, FFOREST-REF-218 on duplicate cell"
run_step "anchor_reject_short" 8 "FFOREST-REF-218" "exit 8, FFOREST-REF-218 on short anchor"
run_step "anchor_reject_trailing" 8 "FFOREST-REF-218" "exit 8, FFOREST-REF-218 on trailing bytes"
run_step "anchor_reject_cell0" 8 "FFOREST-REF-218" "exit 8, FFOREST-REF-218 on cell 0"
run_step "ledger_cell_unlisted_cli" 2 "FFOREST-REF-110" "exit 2, FFOREST-REF-110 on unlisted LedgerCell 9"
run_step "sha256_fips_abc" 0 "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" "exit 0, FIPS 180-4 sha256(abc)"
run_step "world_join_table" 0 "Shadow+Real=None" "exit 0, NL-10 WorldKind join table"
run_step "label_join" 0 "tier=Mnpi statutory=2" "exit 0, Label::join semilattice"
run_step "licence_conflict" 7 "ConflictingObligation(s1)" "exit 7, ConflictingObligation on mismatched terms"
run_step "l01_vector" 0 "2cc39783c223154fea8dfb7c1b1660f2ac2dcbd1c1de8277b0b0dd39b7e50d7d" "exit 0, L-01 BLAKE3 derive_key vector"

exit "$FAIL"
