#!/usr/bin/env python3
"""Fold independent audit records into the canonical MOR_CLAIMS ledger (CLAIM_SCHEMA §9).

Usage: python3 -I .mor/run-20261127T233000Z/repro/fold_audits.py <project_root> > MOR_CLAIMS.next.jsonl
Reads MOR_CLAIMS.jsonl and every .mor/run-*/audit/AUD*.jsonl. A claim audited twice is an error. A claim never
audited keeps its status (AUDIT_PENDING) and is listed on stderr. The original statement is kept as
`original_statement` whenever the auditor supplied a corrected one. Writes nothing itself; the caller validates
the output and then replaces the ledger atomically.
"""
import glob
import json
import re
import sys
from pathlib import Path

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
RUN = ROOT / ".mor" / "run-20261127T233000Z"
claims = [json.loads(l) for l in (ROOT / "MOR_CLAIMS.jsonl").read_text().splitlines() if l.strip()]
audits = {}
for f in sorted(glob.glob(str(RUN / "audit" / "AUD*.jsonl"))):
    for n, line in enumerate(Path(f).read_text().splitlines(), 1):
        if not line.strip():
            continue
        a = json.loads(line)
        cid = a["claim_id"]
        if cid in audits:
            sys.exit(f"claim {cid} audited twice: {audits[cid]['audit_id']} and {a['audit_id']}")
        audits[cid] = a
ok = {"VERIFIED", "PARTIALLY_SUPPORTED", "HYPOTHESIS", "REJECTED", "DUPLICATE", "NON_MATERIAL", "SUPERSEDED"}
pending = []
for c in claims:
    a = audits.get(c["claim_id"])
    if a is None:
        pending.append(c["claim_id"])
        print(json.dumps(c, ensure_ascii=False))
        continue
    if a["outcome"] not in ok:
        sys.exit(f"{a['audit_id']}: bad outcome {a['outcome']}")
    c["status"] = a["outcome"]
    cs = (a.get("corrected_statement") or "").strip()
    if cs and cs != c["statement"]:
        c["original_statement"] = c["statement"]
        c["statement"] = cs
    c["auditor"] = a.get("auditor")
    inspected = [e for e in a.get("evidence_inspected", []) if re.fullmatch(r"E\d{3}", str(e))]
    c["evidence_refs"] = sorted(set(c.get("evidence_refs", [])) | set(inspected))
    if a.get("independence_assessment"):
        c["independence_groups"] = a["independence_assessment"]
    if a.get("remaining_uncertainty"):
        c["uncertainty"] = a["remaining_uncertainty"]
    if a.get("decision_impact"):
        c["decision_impact"] = a["decision_impact"]
    c["audit_record_refs"] = sorted(set(c.get("audit_record_refs", [])) | {a["audit_id"]})
    print(json.dumps(c, ensure_ascii=False))
unknown = sorted(set(audits) - {c["claim_id"] for c in claims})
if unknown:
    sys.exit(f"audits for unknown claims: {unknown}")
print(f"folded {len(audits)}; pending {len(pending)}: {' '.join(pending)}", file=sys.stderr)
