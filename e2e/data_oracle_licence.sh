#!/usr/bin/env bash
# Run on a build host through RCH. Only the default mode checks delivery records.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
exec python3 -I e2e/data_oracle_licence.py "$@"
