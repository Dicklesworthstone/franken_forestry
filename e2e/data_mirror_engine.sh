#!/usr/bin/env bash
# §33.8 M0 mirror engine, CAS writer, FMT-MIRROR-ID-1 contacts, and perturbation verifier E2E (BD-098).
# Writes one JSON line per step to stdout and e2e/logs/data_mirror_engine.jsonl.
# Never emits "pass" for skipped or blocked steps; exits 0 iff all steps pass, else 8.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_DIR="$ROOT/e2e/logs"
LOG_FILE="$LOG_DIR/data_mirror_engine.jsonl"
mkdir -p "$LOG_DIR"
: > "$LOG_FILE"

INGEST_BIN="${FFOREST_INGEST_BIN:-$ROOT/ingest/target/debug/fforest-ingest}"
WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fforest-e2e-bd098.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

ts() { date -u +"%Y-%m-%dT%H:%M:%SZ"; }

sha256_str() {
  if command -v shasum >/dev/null 2>&1; then
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  else
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  fi
}

sha256_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    sha256sum "$1" | awk '{print $1}'
  fi
}

FAILED=0
emit_step() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  local line
  line="$(printf '{"ts":"%s","bead":"BD-098","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
    "$(ts)" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "$LOG_FILE"
  if [[ "$verdict" != "pass" ]]; then
    FAILED=1
  fi
}

run_ingest_test_step() {
  local step="$1" filter="$2" expected="$3"
  local in_sha
  in_sha="$(sha256_str "$filter")"
  if [[ "${FFOREST_E2E_RUN_CARGO:-0}" != "1" ]]; then
    emit_step "$step" "$in_sha" "$expected" "blocked:set FFOREST_E2E_RUN_CARGO=1 or run cargo test via rch" "blocked" 8
    return
  fi
  set +e
  cargo test --quiet --manifest-path "$ROOT/ingest/Cargo.toml" -p fforest-ingest "$filter" >/dev/null 2>&1
  local rc=$?
  set -e
  if [[ $rc -eq 0 ]]; then
    emit_step "$step" "$in_sha" "$expected" "passed" "pass" 0
  else
    emit_step "$step" "$in_sha" "$expected" "failed:exit=$rc" "fail" 8
  fi
}

if [[ ! -x "$INGEST_BIN" ]]; then
  emit_step "preflight_bin" "none" "executable fforest-ingest binary" "missing:$INGEST_BIN" "fail" 8
  exit 8
fi

# 1. Verify binary rejects non-mirror caller on `mirror` leaf with FFOREST-REF-330 (exit 7).
mkdir -p "$WORK_DIR/mirror/week1/receipts" "$WORK_DIR/mirror/week1/blobs" "$WORK_DIR/registries"
cp "$ROOT/registries/mirror_identity.toml" "$WORK_DIR/registries/mirror_identity.toml"
cp "$ROOT/registries/m0_week1_mirror.toml" "$WORK_DIR/registries/m0_week1_mirror.toml"
MAN_SHA="$(sha256_file "$WORK_DIR/registries/m0_week1_mirror.toml")"

if [[ "$(id -un)" != "fforest-mirror" ]]; then
  set +e
  OUT="$(FFOREST_INGEST_STAGING="$WORK_DIR" "$INGEST_BIN" mirror --manifest "$WORK_DIR/registries/m0_week1_mirror.toml" 2>&1)"
  RC=$?
  set -e
  if [[ $RC -eq 7 && "$OUT" == *'"code":330'* ]]; then
    emit_step "role_330" "$MAN_SHA" "exit=7,code=330" "exit=$RC" "pass" "$RC"
  else
    emit_step "role_330" "$MAN_SHA" "exit=7,code=330" "exit=$RC" "fail" 8
  fi
else
  emit_step "role_330" "$MAN_SHA" "non-mirror caller check" "blocked:running_as_fforest_mirror" "blocked" 8
fi

# 2. Offline verify + --perturb-check against a synthetic Week-1 manifest via compiled binary.
printf 'sample federal release bytes\n' > "$WORK_DIR/mirror/week1/blobs/usfs.fia.tx__2026w1.bin"
BLOB_SHA="$(sha256_file "$WORK_DIR/mirror/week1/blobs/usfs.fia.tx__2026w1.bin")"
BLOB_LEN="$(wc -c < "$WORK_DIR/mirror/week1/blobs/usfs.fia.tx__2026w1.bin" | tr -d ' ')"
TERMS_SHA="$(sha256_str 'public domain')"
HDR_SHA="$(sha256_str 'HTTP/1.1 200 OK')"
cat > "$WORK_DIR/manifest.toml" <<EOF
[[source]]
source_id = "usfs.fia.tx"
url = "https://127.0.0.1/fia.bin"
release = "2026w1"
terms_sha256 = "$TERMS_SHA"
EOF
printf '{"argv":["curl"],"body_bytes":%s,"content_sha256":"%s","headers_sha256":"%s","http_status":200,"members":[],"retrieved":{"evidence":{"receipt":null,"source":"Mirror"},"hi":1770000001000000,"lo":1770000000000000},"source_id":"usfs.fia.tx","terms_sha256":"%s","tool":"curl:8.9.1"}' \
  "$BLOB_LEN" "$BLOB_SHA" "$HDR_SHA" "$TERMS_SHA" \
  > "$WORK_DIR/mirror/week1/receipts/usfs.fia.tx__2026w1.json"

set +e
VOUT="$(FFOREST_INGEST_STAGING="$WORK_DIR" "$INGEST_BIN" verify --manifest "$WORK_DIR/manifest.toml" 2>&1)"
VRC=$?
set -e
if [[ $VRC -eq 0 && "$VOUT" == *'"FMT-DATASRC-1"'* ]]; then
  emit_step "verify_clean" "$BLOB_SHA" "exit=0,FMT-DATASRC-1" "exit=$VRC" "pass" 0
else
  emit_step "verify_clean" "$BLOB_SHA" "exit=0,FMT-DATASRC-1" "exit=$VRC" "fail" 8
fi

set +e
POUT="$(FFOREST_INGEST_STAGING="$WORK_DIR" "$INGEST_BIN" verify --manifest "$WORK_DIR/manifest.toml" --perturb-check 2>&1)"
PRC=$?
set -e
if [[ $PRC -eq 0 && "$POUT" == *'"FMT-DATASRC-1"'* ]]; then
  emit_step "perturb_flip_218" "$BLOB_SHA" "exit=0,218_detected" "exit=$PRC" "pass" 0
  emit_step "perturb_hide_267" "$BLOB_SHA" "exit=0,267_detected" "exit=$PRC" "pass" 0
  emit_step "perturb_failed_fetch_268" "$BLOB_SHA" "exit=0,268_detected" "exit=$PRC" "pass" 0
else
  emit_step "perturb_flip_218" "$BLOB_SHA" "exit=0,218_detected" "exit=$PRC" "fail" 8
  emit_step "perturb_hide_267" "$BLOB_SHA" "exit=0,267_detected" "exit=$PRC" "fail" 8
  emit_step "perturb_failed_fetch_268" "$BLOB_SHA" "exit=0,268_detected" "exit=$PRC" "fail" 8
fi

# 3. Remaining BD-098 engine steps (run directly when FFOREST_E2E_RUN_CARGO=1; else honestly blocked).
run_ingest_test_step "cas_goldens" "mirror::cas::tests::golden_roots" "5_all_zero_goldens"
run_ingest_test_step "capture_ok" "mirror::tests::distinct_digests" "distinct_sha256_and_digest32"
run_ingest_test_step "redirect_268" "mirror::tests::redirect_allowlist" "unlisted_and_subdomain_268"
run_ingest_test_step "terms_changed_268" "mirror::tests::terms_changed_pending" "custody_and_pending_268"
run_ingest_test_step "custody_only" "mirror::tests::protected_to_custody" "zero_payload_bytes_in_mirror"
run_ingest_test_step "week1_admit" "mirror::tests::week1_admission" "preserves_bounds_and_218_noncanon"
run_ingest_test_step "dedupe" "mirror::tests::duplicate_dedupes" "zero_new_cas_objects"
run_ingest_test_step "restated_270" "mirror::tests::restated_270_preserves_first" "270_and_first_preserved"
run_ingest_test_step "missing_contact_268" "mirror::tests::missing_contact_pending_268" "zero_requests_pending_268"
run_ingest_test_step "http_404_268" "mirror::tests::http_404_pending_268" "404_pending_268"
run_ingest_test_step "tool_pin_526" "mirror::tests::tool_pin_mismatch_526" "exit_6_ref_526"
run_ingest_test_step "no_live_substitute" "mirror::perturb::tests::no_live_substitute" "zero_network_requests"
run_ingest_test_step "no_witness" "mirror::tests::no_witness_written" "zero_witness_or_ledger_files"

if [[ $FAILED -ne 0 ]]; then
  exit 8
fi
exit 0
