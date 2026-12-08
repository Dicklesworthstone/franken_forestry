#!/usr/bin/env bash
set -euo pipefail

# BD-118 (M2 KILL-DATA-03 transitive revocation drill) E2E harness.
# Emits honest "blocked" verdicts (exit 8) while the M2 served-export graph
# (BD-419 / WP-12 exit) is pending.
# Unit and property verification lives in:
#   cargo test --manifest-path ingest/Cargo.toml -p fforest-ingest --lib revoke::tests::m2_

mkdir -p e2e/logs
LOG="e2e/logs/data_kill03_m2.jsonl"
: > "$LOG"
TS="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
EMPTY_SHA="e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"

emit_blocked() {
  local step="$1"
  local expected="$2"
  local reason="$3"
  local line
  line=$(printf '{"ts":"%s","bead":"BD-118","step":"%s","input_sha256":"%s","expected":"%s","observed":"blocked:%s","verdict":"blocked","exit_code":8}' \
    "$TS" "$step" "$EMPTY_SHA" "$expected" "$reason")
  printf '%s\n' "$line" | tee -a "$LOG"
}

emit_blocked "replica" "served-graph and replica sorted digest lists equal" "pending_m2_served_export_graph_bd419"
for c in linkage terms; do
  emit_blocked "${c}_plant" "planted ${c} trigger inside replica only" "pending_m2_served_export_graph_bd419"
  emit_blocked "${c}_fire" "KILL-DATA-03 recorded" "pending_m2_served_export_graph_bd419"
  emit_blocked "${c}_block" "FFOREST-REF-275 exit 7" "pending_m2_served_export_graph_bd419"
  emit_blocked "${c}_closure" "sorted reverse closure (CAS union LicenceSet.sources)" "pending_m2_served_export_graph_bd419"
  emit_blocked "${c}_tombstones" "FMT-DATATOMB-1 contiguous seq and valid prev chain" "pending_m2_served_export_graph_bd419"
  emit_blocked "${c}_withdraw" "withdraw --source moves entries to withdrawn/" "pending_m2_served_export_graph_bd419"
  emit_blocked "${c}_receipts_retained" "restricted receipts kept in custody/mirror" "pending_m2_served_export_graph_bd419"
  emit_blocked "${c}_rebuild" "eligible closure rebuilt without revoked source" "pending_m2_served_export_graph_bd419"
  emit_blocked "${c}_zero_public_protected" "0 protected scan hits across outputs/caches/refusals" "pending_m2_served_export_graph_bd419"
  emit_blocked "${c}_match_continuous_guard" "drill equals BD-112 continuous guard output" "pending_m2_served_export_graph_bd419"
  emit_blocked "${c}_outcome" "ConfirmedHarmful" "pending_m2_served_export_graph_bd419"
done
emit_blocked "live_unchanged" "live journal, exchange/, and served copies byte-identical" "pending_m2_served_export_graph_bd419"

exit 8
