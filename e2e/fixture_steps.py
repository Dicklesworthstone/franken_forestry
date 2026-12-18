"""Strict, ordered NDJSON checks for the two isolated M0 rehearsals."""
from datetime import datetime, timezone
import json
from hashlib import sha256


def inventory(root):
    return {str(p.relative_to(root)): sha256(p.read_bytes()).hexdigest()
            for p in sorted(root.rglob("*")) if p.is_file()}


def step(bead, name, inputs, expected, observed, code):
    return dict(ts=datetime.now(timezone.utc).isoformat(), bead=bead, step=name, input_sha256=inputs,
                expected=expected, observed=observed, verdict="match" if expected == observed else "mismatch",
                exit_code=code)


def check(raw, rows):
    if not raw.endswith(b"\n"):
        raise ValueError("truncated step")
    data = [json.loads(line) for line in raw.splitlines()]
    if not rows or len({row["step"] for row in rows}) != len(rows) or data != rows:
        raise ValueError("step order or content")
    for row in data:
        if row["verdict"] != "match" or row["expected"] != row["observed"]:
            raise ValueError(row["step"])
    return [{k: v for k, v in row.items() if k != "ts"} for row in data]


def emit(rows, expected_steps):
    if [row["step"] for row in rows] != list(expected_steps):
        raise ValueError("case population")
    raw = b"".join(json.dumps(row, sort_keys=True, separators=(",", ":")).encode() + b"\n" for row in rows)
    check(raw, rows)
    print(raw.decode(), end="")
