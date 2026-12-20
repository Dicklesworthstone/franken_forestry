#!/usr/bin/env bash
# BD-167 fforest-growth::fit core estimation, FMT-FITREC-1, and RECOVER-01 end-to-end probe.
set -euo pipefail
cd "$(dirname "$0")/.."
exec python3 -BI e2e/wp05_probes.py fit
