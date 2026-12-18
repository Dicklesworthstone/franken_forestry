#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
exec python3 -B e2e/wedge_evidence_join.py "$@"
