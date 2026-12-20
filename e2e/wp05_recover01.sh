#!/usr/bin/env bash
# BD-168 checks five replicates per arm and registers a slot only in a disposable fixture.
set -euo pipefail
cd "$(dirname "$0")/.."
exec python3 -BI e2e/wp05_probes.py recover01
